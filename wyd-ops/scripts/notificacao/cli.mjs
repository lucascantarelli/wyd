#!/usr/bin/env node
// Entrada do relatório de CI: junta coleta, modelo e render; escreve o resumo,
// sobe nada (o artefato é da action) e posta no Slack quando há webhook.
//
// Sai com código 1 quando algum job ficou sem domínio: o aviso não é decorativo —
// nome que não casa com `DOMINIOS` reprova o `notificar resultado` e, com ele, o run.
//
// O fluxo mora em `executar()`, que recebe a coleta e o ambiente por parâmetro e
// devolve o código de saída em vez de chamar `process.exit`: é essa costura que
// deixa o teste exercitar a anotação e o exit code sem `gh`, sem GitHub e sem
// webhook (no Windows um `gh` falso no PATH nem roda — o Node recusa `.cmd` sem
// shell).
//
// Fora do Actions dá para rodar contra um run real, que é como a paridade com o
// aviso antigo foi provada:
//
//   node wyd-ops/scripts/notificacao/cli.mjs --run 46138711791 \
//     --repo lucascantarelli/wyd --dry-run
//
// `--dry-run` valida o payload e imprime o JSON em vez de postar.

import { appendFileSync, mkdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";
import { parseArgs } from "node:util";

import { coletar as coletarReal } from "./coleta.mjs";
import { montarModelo } from "./modelo.mjs";
import { anotacaoDeDominio, linhaDoAviso, markdown } from "./texto.mjs";
import { payloadSlack, validarPayload } from "./slack.mjs";

const AJUDA = [
  "uso: node cli.mjs [--run ID] [--repo dono/nome] [--workflow nome] [--saida arquivo]",
  "                   [--dry-run] [--sem-slack] [--sem-cobertura] [--json]",
  "",
  "Sem --run/--repo usa GITHUB_RUN_ID e GITHUB_REPOSITORY. Em CI, escreve o resumo em",
  "$RUNNER_TEMP/resumo.md, anexa em $GITHUB_STEP_SUMMARY e posta em $SLACK_WEBHOOK_URL.",
].join("\n");

/**
 * Roda o relatório e devolve o código de saída.
 *
 * @param {object} [opcoes]
 * @param {string[]} [opcoes.argv] argumentos da linha de comando, sem `node`/script
 * @param {Record<string, string|undefined>} [opcoes.env] ambiente (CI e webhook)
 * @param {Function} [opcoes.coleta] `coletar` de `coleta.mjs`, injetável no teste
 * @param {Function} [opcoes.log] saída normal
 * @param {Function} [opcoes.erro] saída de erro
 * @param {Function} [opcoes.postar] `fetch`, injetável no teste
 * @returns {Promise<number>} 1 quando há job sem domínio ou o Slack falha
 */
export async function executar({
  argv = process.argv.slice(2),
  env = process.env,
  coleta = coletarReal,
  log = console.log,
  erro = console.error,
  postar = fetch,
} = {}) {
  const { values } = parseArgs({
    args: argv,
    options: {
      run: { type: "string" },
      repo: { type: "string" },
      workflow: { type: "string" },
      saida: { type: "string" },
      "dry-run": { type: "boolean", default: false },
      "sem-slack": { type: "boolean", default: false },
      "sem-cobertura": { type: "boolean", default: false },
      json: { type: "boolean", default: false },
      ajuda: { type: "boolean", default: false },
    },
    allowPositionals: false,
  });

  if (values.ajuda) {
    log(AJUDA);
    return 0;
  }

  const repo = values.repo ?? env.GITHUB_REPOSITORY ?? "";
  const runId = values.run ?? env.GITHUB_RUN_ID ?? "";
  const workflow = values.workflow ?? env.WORKFLOW ?? "";

  const { dados, avisos } = coleta({
    repo,
    runId,
    workflow,
    baixarCobertura: !values["sem-cobertura"],
  });

  for (const aviso of avisos) log(`::warning::${aviso}`);

  const modelo = montarModelo(dados);
  const resumo = markdown(modelo);

  // Job sem domínio também vira anotação do run: summary e Slack são fáceis de não
  // abrir, e a anotação aparece na página do run real, sem depender da suíte ter
  // rodado. Além de avisar, reprova: é o guarda que o teste do `ci.yml` não alcança,
  // porque o nome só existe em runtime.
  const anotacao = anotacaoDeDominio(modelo.jobs);
  const bloqueiaPorDominio = Boolean(anotacao);
  if (anotacao) {
    log(`::warning::${anotacao}`);
    log(`::error::${anotacao} O run reprova por isso.`);
  }

  // Sem `RUNNER_TEMP` (execução local) o resumo vai para o temp do sistema, não para
  // a raiz do repositório — arquivo de raiz fora da lista de ferramentas reprova o `layout`.
  const destino = values.saida ?? join(env.RUNNER_TEMP ?? tmpdir(), "resumo.md");
  mkdirSync(dirname(destino), { recursive: true });
  writeFileSync(destino, resumo, "utf8");

  if (env.GITHUB_STEP_SUMMARY) {
    appendFileSync(env.GITHUB_STEP_SUMMARY, resumo, "utf8");
  }

  log(resumo);
  log(`resumo escrito em ${destino}`);

  const payload = validarPayload(payloadSlack(modelo));
  log(`aviso montado: ${linhaDoAviso(modelo)}`);

  if (values.json) log(JSON.stringify(modelo, null, 2));

  if (values["dry-run"]) {
    log(JSON.stringify(payload, null, 2));
    log("dry-run: payload validado e não enviado.");
    // O dry-run reproduz o veredito do run, não só o texto: com job sem domínio ele
    // também sai 1, senão a conferência local diria que o run passaria.
    return bloqueiaPorDominio ? 1 : 0;
  }

  const webhook = env.SLACK_WEBHOOK_URL;
  if (!webhook || values["sem-slack"]) {
    log("SLACK_WEBHOOK_URL ausente (ou --sem-slack): aviso no Slack ignorado.");
    return bloqueiaPorDominio ? 1 : 0;
  }

  const resposta = await postar(webhook, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(payload),
  });

  if (!resposta.ok) {
    const corpo = (await resposta.text()).slice(0, 300);
    erro(`::error::Slack respondeu ${resposta.status}: ${corpo}`);
    return 1;
  }

  log("aviso enviado ao Slack");
  return bloqueiaPorDominio ? 1 : 0;
}

// Só roda quando este arquivo é a entrada (`node cli.mjs`); importado pelo teste,
// não executa nada e deixa o teste chamar `executar()` com o que quiser.
const chamadoDiretamente =
  Boolean(process.argv[1]) && import.meta.url === pathToFileURL(process.argv[1]).href;

if (chamadoDiretamente) process.exit(await executar());
