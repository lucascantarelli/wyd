// Guarda de CI do `e2e-fronteira-papel.sh`: no CI, o script usa o banco do job e exige as três
// DSNs. Sem elas precisa sair com 2 e nomear o que falta — nunca cair no modo `db-test`, que o
// job não tem (o erro apareceria longe da causa, como falha de `docker compose`).
//
// O script é executado de verdade, mas todo caso termina antes de qualquer `docker`/`cargo`:
// nenhum container sobe e nenhum binário é compilado.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { test } from "node:test";

const RAIZ = resolve(import.meta.dirname, "../../..");
const SCRIPT = "wyd-ops/scripts/ci/e2e-fronteira-papel.sh";
const DSNs = ["DATABASE_URL", "WYD_ADMIN_DB_URL", "WYD_TEST_ADMIN_URL"];

/** Ambiente mínimo: sem as DSNs e sem as variáveis de CI herdadas do runner. */
function ambiente(extra) {
  const env = { ...process.env };
  for (const nome of [...DSNs, "CI", "GITHUB_ACTIONS"]) delete env[nome];
  return { ...env, ...extra };
}

function rodar(extra) {
  const { status, stdout, stderr } = spawnSync("bash", [SCRIPT], {
    cwd: RAIZ,
    env: ambiente(extra),
    encoding: "utf8",
  });
  return { status, saida: `${stdout}${stderr}` };
}

test("no CI sem DSN alguma, sai com 2 e nomeia as três", () => {
  const { status, saida } = rodar({ CI: "true" });
  assert.equal(status, 2, `esperado exit 2, veio ${status}: ${saida}`);
  assert.match(saida, /faltando: DATABASE_URL WYD_ADMIN_DB_URL WYD_TEST_ADMIN_URL/, saida);
  assert.match(saida, /db-test/, "a mensagem deveria dizer que o modo `db-test` é só fora do CI");
  assert.doesNotMatch(saida, /docker compose/, "não pode tentar subir o `db-test`");
});

test("no CI com só uma DSN, nomeia exatamente as que faltam", () => {
  const { status, saida } = rodar({ CI: "true", DATABASE_URL: "postgres://wyd_portal:test@127.0.0.1:5432/wyd" });
  assert.equal(status, 2, `esperado exit 2, veio ${status}: ${saida}`);
  assert.match(saida, /faltando: WYD_ADMIN_DB_URL WYD_TEST_ADMIN_URL/, `faltando errado: ${saida}`);
});

test("`GITHUB_ACTIONS=true` aciona a mesma guarda que `CI=true`", () => {
  const { status, saida } = rodar({ GITHUB_ACTIONS: "true" });
  assert.equal(status, 2, `esperado exit 2, veio ${status}: ${saida}`);
  assert.match(saida, /faltando: DATABASE_URL WYD_ADMIN_DB_URL WYD_TEST_ADMIN_URL/, saida);
});

test("fora do CI a guarda não barra: a falta das DSNs vira erro do modo container", () => {
  // Sem `CI`, o script escolhe o modo container; um `PATH` sem `node` e sem `docker` faz o
  // helper de banco falhar rápido, antes de subir qualquer coisa. O que se prova é que a
  // saída não é a da guarda (2 com "faltando:").
  const { status, saida } = rodar({ PATH: "/nonexistent" });
  assert.notEqual(status, 2, `fora do CI a guarda não vale: ${saida}`);
  assert.doesNotMatch(saida, /faltando:/, "a mensagem da guarda não deveria aparecer fora do CI");
});

test("o cabeçalho do script declara a regra da guarda", () => {
  const texto = readFileSync(resolve(RAIZ, SCRIPT), "utf8");
  assert.match(texto, /No CI \(`CI` ou `GITHUB_ACTIONS`\), faltar qualquer DSN é erro/);
});
