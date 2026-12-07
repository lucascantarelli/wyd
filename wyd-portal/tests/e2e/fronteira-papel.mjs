/**
 * Fronteira de papel ponta a ponta: portal real + `wyd-admin` real + PostgreSQL real.
 *
 * Prova, com os processos de verdade:
 *   1. `POST /api/conta/personagens` devolve 201 e a conta nasce — o portal chamou o admin;
 *   2. `game.account_wallet.coin` é 0 — quem escreveu foi o `wyd_admin`, na transação dele;
 *   3. `wyd_portal` recebe SQLSTATE 42501 ao tentar `INSERT INTO game.account` direto.
 *
 * `make e2e-fronteira` preenche o contrato abaixo em dois modos: `db-test` descartável no host,
 * ou o PostgreSQL já preparado do job (CI), quando as três DSNs vêm do ambiente e nada é montado.
 *   DATABASE_URL        DSN do papel `wyd_portal` — é com ela que o portal conecta
 *   SESSION_SECRET      chave HS256 do cookie (mínimo 32 caracteres)
 *   WYD_ADMIN_DB_URL    DSN do papel `wyd_admin` — é com ela que o admin conecta
 *   WYD_TEST_ADMIN_URL  DSN superusuário, só para ativar a pessoa, ler `coin` e limpar
 *   WYD_ADMIN_BIN       opcional: caminho do binário; sem ela vale `target/debug/wyd-admin`
 */
import assert from "node:assert/strict";
import { randomBytes, randomInt } from "node:crypto";
import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { Pool } from "pg";

function obrigatoria(nome) {
  const valor = process.env[nome];
  if (!valor || !valor.trim()) {
    throw new Error(`${nome} é obrigatória para o E2E da fronteira de papel`);
  }
  return valor;
}

const databaseUrl = obrigatoria("DATABASE_URL");
const adminDbUrl = obrigatoria("WYD_ADMIN_DB_URL");
const superUrl = obrigatoria("WYD_TEST_ADMIN_URL");
const sessionSecret = obrigatoria("SESSION_SECRET");

const aqui = path.dirname(fileURLToPath(import.meta.url));
const portalDir = path.resolve(aqui, "../..");
const repoRoot = path.resolve(portalDir, "..");

/** Resolve o binário pelo próprio arquivo: o shell pode entregar caminho no formato do MSYS. */
function caminhoDoAdmin() {
  const informado = process.env.WYD_ADMIN_BIN?.trim();
  const bruto = informado
    ? path.resolve(repoRoot, informado)
    : path.join(repoRoot, "target", "debug", "wyd-admin");
  return existsSync(bruto) ? bruto : `${bruto}.exe`;
}
const adminPort = 38100 + randomInt(0, 900);
const portalPort = 3300 + randomInt(0, 90);
const base = `http://127.0.0.1:${portalPort}`;
const adminBase = `http://127.0.0.1:${adminPort}`;
const serviceToken = `e2e-${randomBytes(16).toString("hex")}`;
const stamp = `${Date.now()}-${randomBytes(2).toString("hex")}`;
const email = `fronteira-${stamp}@example.test`;
const password = "Senha-forte-2026!";
const login = `e2e${stamp.replace(/-/g, "").slice(-10)}`.slice(0, 16);

const portalDb = new Pool({ connectionString: databaseUrl, max: 2 });
const superDb = new Pool({ connectionString: superUrl, max: 2 });

let admin, portal;
let adminLog = "";
let portalLog = "";
let personId;
let accountId;

function coletar(stream, destino) {
  stream.on("data", (chunk) => {
    if (destino === "admin") adminLog += chunk;
    else portalLog += chunk;
  });
}

async function esperar(url, rotulo, tentativas = 120) {
  for (let i = 0; i < tentativas; i += 1) {
    try {
      const resposta = await fetch(url);
      if (resposta.ok) return;
    } catch {
      // ainda subindo
    }
    await new Promise((resolve) => setTimeout(resolve, 250));
  }
  throw new Error(`${rotulo} não respondeu em ${url}\nadmin:\n${adminLog}\nportal:\n${portalLog}`);
}

async function request(caminho, { cookie, ...opcoes } = {}) {
  const resposta = await fetch(`${base}${caminho}`, {
    redirect: "manual",
    ...opcoes,
    headers: { ...(cookie ? { cookie } : {}), ...(opcoes.headers ?? {}) },
  });
  const texto = await resposta.text();
  let dados = {};
  try {
    dados = texto ? JSON.parse(texto) : {};
  } catch {
    dados = { texto };
  }
  return { resposta, dados, texto };
}

async function post(caminho, corpo, { cookie, ...headers } = {}) {
  return request(caminho, {
    method: "POST",
    cookie,
    headers: { "content-type": "application/json", ...headers },
    body: JSON.stringify(corpo),
  });
}

function cookieDeSessao(resposta) {
  const linhas = resposta.headers.getSetCookie?.() ?? [resposta.headers.get("set-cookie")].filter(Boolean);
  for (const linha of linhas) {
    const par = linha.split(";")[0];
    if (par.startsWith("wyd_session=") && par.length > "wyd_session=".length) return par;
  }
  return "";
}

async function subirAdmin() {
  const bin = caminhoDoAdmin();
  assert.ok(existsSync(bin), `binário do wyd-admin não encontrado em ${bin}`);
  admin = spawn(bin, [], {
    env: {
      ...process.env,
      WYD_DB_URL_ADMIN: adminDbUrl,
      WYD_ADMIN_SERVICE_TOKEN: serviceToken,
      WYD_GATEWAY_BIND: `127.0.0.1:${adminPort}`,
    },
    stdio: ["ignore", "pipe", "pipe"],
  });
  coletar(admin.stdout, "admin");
  coletar(admin.stderr, "admin");
  await esperar(`${adminBase}/health`, "wyd-admin");
}

async function subirPortal() {
  assert.ok(
    existsSync(path.join(portalDir, ".next", "BUILD_ID")),
    "portal não compilado: rode `npm run build` em wyd-portal (ou use `make e2e-fronteira`)",
  );
  portal = spawn(
    process.execPath,
    ["node_modules/next/dist/bin/next", "start", "-p", String(portalPort), "-H", "127.0.0.1"],
    {
      cwd: portalDir,
      env: {
        ...process.env,
        NODE_ENV: "production",
        DATABASE_URL: databaseUrl,
        SESSION_SECRET: sessionSecret,
        WYD_ADMIN_URL: adminBase,
        WYD_ADMIN_TOKEN: serviceToken,
      },
      stdio: ["ignore", "pipe", "pipe"],
    },
  );
  coletar(portal.stdout, "portal");
  coletar(portal.stderr, "portal");
  await esperar(`${base}/api/health`, "portal");
}

async function limpar() {
  // Best-effort num banco descartável: falha aqui não pode esconder o erro que derrubou o teste.
  try {
    if (accountId) {
      // `account_wallet` e `account` são `ON DELETE RESTRICT`; a ordem é obrigatória.
      await superDb.query("DELETE FROM game.account_wallet WHERE account_id = $1", [accountId]);
      await superDb.query("DELETE FROM game.account WHERE id = $1", [accountId]);
    }
    if (personId) {
      // Perfil, consentimento, sessão, token e MFA caem por `ON DELETE CASCADE`.
      await superDb.query("DELETE FROM portal.person WHERE id = $1", [personId]);
    }
  } catch {
    // silêncio intencional
  }
  await Promise.allSettled([portalDb.end(), superDb.end()]);
  for (const filho of [portal, admin]) {
    if (filho && filho.exitCode === null) filho.kill();
  }
}

try {
  await subirAdmin();
  await subirPortal();

  const cadastro = await post("/api/auth/register", {
    email,
    password,
    displayName: "Fronteira E2E",
    acceptTerms: true,
    acceptPrivacy: true,
  });
  assert.equal(cadastro.resposta.status, 201, `cadastro deveria ser 201: ${cadastro.texto}`);

  // O token de verificação só sai em desenvolvimento; aqui a ativação é fixture explícita.
  const ativada = await superDb.query(
    `UPDATE portal.person SET status = 'active', email_verified_at = now()
      WHERE email_fold = lower($1) RETURNING id`,
    [email],
  );
  assert.equal(ativada.rowCount, 1, "pessoa deveria existir para ativar");
  personId = String(ativada.rows[0].id);

  const loginResp = await post("/api/auth/login", { email, password });
  assert.equal(loginResp.resposta.status, 200, `login deveria ser 200: ${loginResp.texto}`);
  const cookie = cookieDeSessao(loginResp.resposta);
  assert.ok(cookie, "login deveria emitir o cookie wyd_session");

  // Sem `Origin`: `sameOrigin` libera a ausência do header; a exigência de `Origin` em mutação
  // fica com o contrato de abuso do portal, que tem prova própria.
  const chave = `fronteira-${stamp}`;
  const criada = await post(
    "/api/conta/personagens",
    { login, password: "Senha-do-jogo-2026!", pin: "1234" },
    { cookie, "idempotency-key": chave },
  );
  assert.equal(
    criada.resposta.status,
    201,
    `criação de conta deveria ser 201 (portal → wyd-admin): ${criada.texto}`,
  );
  accountId = String(criada.dados.account?.id ?? "");
  assert.match(accountId, /^\d+$/, `resposta deveria trazer o id da conta: ${criada.texto}`);

  const conta = await superDb.query(
    "SELECT person_id::text AS person_id, slot FROM game.account WHERE id = $1",
    [accountId],
  );
  assert.equal(conta.rowCount, 1, "a conta deveria existir em game.account");
  assert.equal(conta.rows[0].person_id, personId, "a conta deveria pertencer à pessoa da sessão");

  const carteira = await superDb.query(
    "SELECT coin FROM game.account_wallet WHERE account_id = $1",
    [accountId],
  );
  assert.equal(carteira.rowCount, 1, "a carteira deveria nascer na mesma transação da conta");
  assert.equal(String(carteira.rows[0].coin), "0", "a carteira deveria nascer com coin 0");

  // A fronteira: o papel do portal não tem USAGE em `game` (P-17), então o INSERT direto é negado.
  let recusa;
  try {
    await portalDb.query(
      `INSERT INTO game.account (person_id, slot, login, password_hash)
       VALUES ($1, 9, $2, 'x')`,
      [Number(personId), `x${stamp.slice(-8)}`],
    );
    assert.fail("wyd_portal não deveria conseguir inserir em game.account");
  } catch (erro) {
    recusa = erro;
  }
  assert.equal(recusa.code, "42501", `esperado SQLSTATE 42501, veio ${recusa.code}: ${recusa.message}`);

  console.log(
    `e2e fronteira: 201 no portal, conta ${accountId} com coin 0, INSERT direto recusado com 42501`,
  );
} catch (erro) {
  console.error(String(erro));
  if (adminLog) console.error(`--- wyd-admin ---\n${adminLog}`);
  if (portalLog) console.error(`--- portal ---\n${portalLog}`);
  process.exitCode = 1;
} finally {
  await limpar();
}
