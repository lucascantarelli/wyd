// Regressão do relatório de CI: as duas grandezas de tempo, os rótulos que
// enganavam e os limites do Block Kit.
//
// Dado montado em memória, sem id mágico, `sleep` ou estado global: o modelo, o
// render e o payload são puros e o teste não fala com o GitHub nem com o Slack.

import assert from "node:assert/strict";
import { readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { resolve } from "node:path";
import { test } from "node:test";

import { pastaDeCobertura } from "../../scripts/notificacao/coleta.mjs";
import { JOB_DE_AVISO, dominioDoJob, duracaoSegundos, montarModelo } from "../../scripts/notificacao/modelo.mjs";
import { formatarDuracao, linhaDoAviso, markdown } from "../../scripts/notificacao/texto.mjs";
import { LIMITES, escapar, payloadSlack, textoDoAviso, validarPayload } from "../../scripts/notificacao/slack.mjs";
import { motivoDoJob, motivosPulados } from "../../scripts/notificacao/workflow.mjs";

test("cobertura desce para o temp do sistema, nunca para a raiz do repositório", () => {
  const raiz = resolve(process.cwd());
  const local = pastaDeCobertura({});
  try {
    assert.ok(local.temporaria, "fora do CI a pasta é descartável e sai depois da leitura");
    const caminho = resolve(local.caminho);
    assert.ok(caminho.startsWith(resolve(tmpdir())), `pasta de trabalho fora do temp: ${caminho}`);
    assert.ok(!caminho.startsWith(raiz), "o download não pode cair na raiz do repositório");
    assert.ok(!resolve(local.caminho, "cob-wyd-db").startsWith(raiz), "`cob-<crate>/` na raiz reprova o layout");
  } finally {
    rmSync(local.caminho, { recursive: true, force: true });
  }

  const ci = pastaDeCobertura({ RUNNER_TEMP: "C:/runner/_temp" });
  assert.deepEqual(ci, { caminho: "C:/runner/_temp", temporaria: false }, "no CI a pasta é do runner, não se apaga");
});

const AGORA = new Date("2026-11-28T11:15:00Z");
const SHA = "f8e51d946887165390067766ea245f5e74853dc3";

function job(nome, conclusao, inicio, fim, extra = {}) {
  return { nome, conclusao, inicio, fim, url: `https://exemplo.test/job/${encodeURIComponent(nome)}`, ...extra };
}

function dados(overrides = {}) {
  return {
    workflow: "ci",
    run: {
      numero: 99,
      tentativa: 1,
      evento: "pull_request",
      ref: "chore/ci-centralizacao-proposta",
      sha: SHA,
      url: "https://exemplo.test/run/99",
      workflowId: 407278205,
      criadoEm: "2026-11-28T11:11:37Z",
      atualizadoEm: "2026-11-28T11:13:19Z",
    },
    // 74 s de relógio (primeiro início → último fim) contra 206 s de soma:
    // é a diferença que o aviso antigo escondia atrás de "Σ Soma dos jobs".
    jobs: [
      job("pg / runner", "success", "2026-11-28T11:11:37Z", "2026-11-28T11:12:51Z"),
      job("wyd-portal", "success", "2026-11-28T11:11:37Z", "2026-11-28T11:12:42Z"),
      job("pg / schema", "success", "2026-11-28T11:11:37Z", "2026-11-28T11:12:24Z"),
      job("cobertura", "success", "2026-11-28T11:11:40Z", "2026-11-28T11:12:00Z"),
      job("publicar no GitHub Pages", "skipped", null, null, { motivo: "github.event_name == 'push'" }),
      job(JOB_DE_AVISO, null, "2026-11-28T11:12:55Z", null),
    ],
    commit: {
      sha: SHA,
      autor: "lucascantarelli",
      assunto: "fix(ci): aviso | legível",
      data: "2026-11-28T11:10:00Z",
      url: `https://exemplo.test/commit/${SHA}`,
    },
    pr: { numero: 242, titulo: "chore(ci): relatório único por run", url: "https://exemplo.test/pr/242", autor: "lucascantarelli" },
    issue: { numero: 7, titulo: "Notificação do CI", url: "https://exemplo.test/issue/7", estado: "OPEN" },
    amostra: [
      { conclusao: "success", fim: "2026-11-27T10:00:00Z" },
      { conclusao: "failure", fim: "2026-11-28T10:00:00Z" },
      { conclusao: "cancelled", fim: "2026-11-28T10:10:00Z" },
      { conclusao: "success", fim: "2026-11-28T10:20:00Z" },
    ],
    cobertura: [
      { crate: "wyd-db", pct: 67.77 },
      { crate: "wyd-launcher", pct: 0 },
    ],
    autor: "lucascantarelli",
    ...overrides,
  };
}

const modelo = (overrides, opcoes) => montarModelo(dados(overrides), { agora: AGORA, ...opcoes });

test("duração ignora ponta ausente e não devolve negativo", () => {
  assert.equal(duracaoSegundos("2026-11-28T11:11:37Z", "2026-11-28T11:12:51Z"), 74);
  assert.equal(duracaoSegundos(null, "2026-11-28T11:12:51Z"), null);
  assert.equal(duracaoSegundos("2026-11-28T11:13:00Z", "2026-11-28T11:12:00Z"), 0);
});

test("tempo de pipeline e consumo de runner são grandezas diferentes", () => {
  const m = modelo();
  assert.equal(m.tempo.pipelineSegundos, 74, "parede: primeiro início → último fim");
  assert.equal(m.tempo.consumoSegundos, 206, "soma das durações dos jobs");
  assert.notEqual(m.tempo.pipelineSegundos, m.tempo.consumoSegundos);
  assert.equal(m.tempo.paralelismo, 2.8, "consumo ÷ pipeline, uma casa decimal");
});

test("o job de aviso não entra na contagem nem no veredito", () => {
  const m = modelo();
  assert.equal(m.jobs.total, 5);
  assert.equal(m.jobs.ok, 4);
  assert.equal(m.jobs.pulado, 1);
  assert.equal(m.jobs.falha, 0);
  assert.equal(m.veredito, "sucesso");
});

test("job pulado aparece uma vez só, na tabela de Jobs, com o motivo", () => {
  const m = modelo();
  const publicacao = m.jobs.grupos.find((grupo) => grupo.nome === "Publicação");
  assert.deepEqual(publicacao.jobs.map((job) => job.nome), ["publicar no GitHub Pages"]);
  assert.equal(publicacao.jobs[0].motivo, "github.event_name == 'push'");
  assert.equal(publicacao.pulado, 1);
  assert.match(
    markdown(m),
    /• \[publicar no GitHub Pages\]\([^)]+\) — pulado por `github\.event_name == 'push'`/,
  );
});

test("domínios agrupam todos os jobs, na ordem do dashboard", () => {
  const m = modelo();
  assert.deepEqual(m.jobs.grupos.map((grupo) => grupo.nome), ["Código", "Banco de dados", "Imagem", "Publicação"]);
  assert.equal(
    m.jobs.grupos.reduce((soma, grupo) => soma + grupo.jobs.length, 0),
    m.jobs.total,
    "nenhum job some e nenhum é contado duas vezes",
  );
  assert.equal(dominioDoJob("gate-security"), "Segurança");
  assert.equal(dominioDoJob("construir e publicar"), "Imagem");
  assert.equal(dominioDoJob("job desconhecido"), "Outros");
});

// Conta o nome no texto **visível**: o caminho do job aparece dentro da URL do log
// (`/job/wyd-portal`), e isso não é o job sendo listado duas vezes.
function ocorrencias(texto, agulha) {
  return texto.replace(/https?:\/\/[^\s|)>]+/g, "").split(agulha).length - 1;
}

function textosDoSlack(payload) {
  return payload.attachments[0].blocks
    .flatMap((bloco) => [
      bloco.text?.text,
      ...(bloco.fields ?? []).map((campo) => campo.text),
      ...(bloco.elements ?? []).map((elemento) => elemento.text ?? ""),
    ])
    .filter(Boolean)
    .join("\n");
}

test("cada job aparece uma vez por canal", () => {
  const m = modelo();
  const nomes = ["pg / runner", "wyd-portal", "pg / schema", "cobertura", "publicar no GitHub Pages"];
  const payload = payloadSlack(m);
  const canais = { markdown: markdown(m), slack: `${payload.text}\n${textosDoSlack(payload)}` };
  for (const [canal, texto] of Object.entries(canais)) {
    for (const nome of nomes) {
      assert.equal(ocorrencias(texto, nome), 1, `${canal} repete \`${nome}\``);
    }
    assert.equal(ocorrencias(texto, "chore/ci-centralizacao-proposta"), 1, `${canal} repete a ref`);
  }
});

test("o Slack tem um título só, e ele é o `text` da mensagem", () => {
  const payload = payloadSlack(modelo());
  assert.equal(payload.text, "PR #242 — chore(ci): relatório único por run");
  assert.equal(
    payload.attachments[0].blocks.filter((bloco) => bloco.type === "header").length,
    0,
    "`header` repetia o título acima do anexo",
  );
  assert.doesNotMatch(payload.text, /\n/, "o título é uma linha só");
});

test("falha marca o job com ❌ nos dois canais, como a ação promete", () => {
  const m = modelo({
    jobs: [
      job("pg / runner", "failure", "2026-11-28T11:11:37Z", "2026-11-28T11:12:51Z"),
      job(JOB_DE_AVISO, null, "2026-11-28T11:12:55Z", null),
    ],
  });
  const md = markdown(m);
  assert.match(md, /^❌ Falha$/m);
  assert.match(md, /• \[pg \/ runner\]\([^)]+\) — 1m 14s ❌/, "a linha do job tem que levar ❌");
  assert.match(md, /1 job · 1m 14s · ❌ 1/, "o subtítulo do domínio conta a falha");
  assert.match(md, /❌ \*\*1 job\(s\) falharam\.\*\*/);

  const textos = textosDoSlack(payloadSlack(m));
  assert.match(textos, /pg \/ runner> — 1m 14s ❌/);
  assert.match(textos, /\*1 job\(s\) falharam\*/);
});

test("job pulado sem `if:` renderiza só `pulado`, sem motivo inventado", () => {
  const m = modelo({
    jobs: [job("publicar no GitHub Pages", "skipped", "2026-11-28T11:11:37Z", "2026-11-28T11:11:37Z")],
  });
  assert.match(markdown(m), /— pulado$/m);
  assert.match(markdown(m), /1 job · — · ⏭️ 1/, "sem tempo medido o subtítulo não inventa `0s`");
  assert.match(textosDoSlack(payloadSlack(m)), /— pulado$/m);
});

test("falha muda o veredito e entra na lista de falhas", () => {
  const m = modelo({
    jobs: [
      job("pg / runner", "failure", "2026-11-28T11:11:37Z", "2026-11-28T11:12:51Z"),
      job(JOB_DE_AVISO, null, "2026-11-28T11:12:55Z", null),
    ],
  });
  assert.equal(m.veredito, "falha");
  assert.deepEqual(m.jobs.falhas.map((f) => f.nome), ["pg / runner"]);
});

test("DORA usa o N real da amostra e ignora run cancelado", () => {
  const m = modelo();
  assert.equal(m.dora.amostra, 4, "não é 30: é o que a branch devolveu");
  assert.equal(m.dora.falhas, 1, "cancelled não é incidente");
  assert.equal(m.dora.taxa, 25);
  assert.equal(m.dora.mttrSegundos, 1200, "falha 10:00 → sucesso seguinte 10:20");
  assert.equal(m.dora.verdes7, 2);
});

test("lead time de pull_request vem do commit do head e é marcado como proxy", () => {
  const pr = modelo();
  assert.equal(pr.dora.leadSegundos, 300);
  assert.equal(pr.dora.leadProxy, true);
  assert.equal(pr.dora.leadCommit, "f8e51d9");

  const push = modelo({ run: { ...dados().run, evento: "push" } });
  assert.equal(push.dora.leadProxy, false);
});

test("amostra da branch padrão é declarada, não confundida com a branch do run", () => {
  const m = modelo({ amostraEscopo: "padrão", amostraBranch: "develop" });
  assert.match(markdown(m), /_amostra de `develop`, porque esta branch não tem histórico\._/);
  assert.match(JSON.stringify(payloadSlack(m)), /amostra: develop/);
});

test("cobertura 0 vira ausência, não 0%", () => {
  const m = modelo();
  assert.deepEqual(m.cobertura, [{ crate: "wyd-db", pct: 67.77 }]);

  const vazia = modelo({ cobertura: [{ crate: "wyd-db", pct: 0 }] });
  assert.deepEqual(vazia.cobertura, []);
  assert.match(markdown(vazia), /🧮 \*\*Cobertura\*\* —/);
});

test("markdown abre com título, estado e Métricas, sem numeração", () => {
  const texto = markdown(modelo());
  assert.match(texto, /^# PR #242 — chore\(ci\): relatório único por run/);
  assert.match(texto, /^✅ Sucesso$/m);
  assert.doesNotMatch(texto, /\d · (Resumo|Tempo|Entrega|Ação)/, "sem numeração de seção");
  assert.match(texto, /## Métricas/);
  assert.match(texto, /⏱ \*\*Tempo de pipeline\*\* 1m 14s/);
  assert.match(texto, /🔋 \*\*Consumo de runner\*\* 3m 26s/);
  assert.match(texto, /consumo é a soma das durações dos jobs/);
  assert.match(texto, /⚡ \*\*Paralelismo\*\* 2,8×/);
  assert.match(texto, /📉 \*\*Falhas na amostra\*\* 1 de 4 \(25%\)/);
  assert.match(texto, /commit do PR → aviso/);
  assert.match(texto, /## O que fazer\?/);
});

test("markdown identifica PR, issue e autor quando existem e omite quando não", () => {
  const texto = markdown(modelo());
  assert.match(texto, /^# PR #242 — /);
  assert.match(texto, /🎯 Issue \[#7\]\(https:\/\/exemplo\.test\/issue\/7\)/);
  assert.match(texto, /📌 Commit `f8e51d9` — fix\(ci\): aviso \| legível · `lucascantarelli`/);

  const sem = markdown(modelo({ pr: null, issue: null, commit: null }));
  assert.doesNotMatch(sem, /🎯 Issue/);
  assert.match(sem, /^# ci — chore\/ci-centralizacao-proposta/);
  assert.doesNotMatch(sem, /📌 Commit/);
});

test("linha do log resume pipeline e consumo", () => {
  assert.equal(
    linhaDoAviso(modelo()),
    "✅ ci Sucesso · chore/ci-centralizacao-proposta (5 jobs, pipeline 1m 14s, consumo 3m 26s, 0 falha(s), amostra 1/4)",
  );
});

test("payload do Slack tem quebra de linha real, não barra invertida", () => {
  const textos = textosDoSlack(payloadSlack(modelo()));
  assert.match(textos, /✅ \*Sucesso\*\n/);
  assert.match(textos, /🎯 \*Issue\* <https:\/\/exemplo\.test\/issue\/7\|#7>/);
  assert.ok(!textos.includes("\\n"), "o `\\n` literal era o defeito do aviso antigo");
});

test("payload do Slack escapa markup e separa as duas grandezas de tempo", () => {
  const payload = payloadSlack(modelo({ commit: { ...dados().commit, assunto: "fix: A & B <c>" } }));
  const textos = textosDoSlack(payload);
  assert.match(textos, /A &amp; B &lt;c&gt;/);
  assert.match(textos, /\*Tempo de pipeline\* 1m 14s/);
  assert.match(textos, /\*Consumo de runner\* 3m 26s/);
});

test("payload do Slack leva PR no título, issue no estado e o motivo do pulo", () => {
  const payload = payloadSlack(modelo());
  assert.equal(payload.text, "PR #242 — chore(ci): relatório único por run");
  const textos = textosDoSlack(payload);
  assert.match(textos, /\*Issue\* <https:\/\/exemplo\.test\/issue\/7\|#7>/);
  assert.match(textos, /pulado por `github\.event_name == 'push'`/);
});

test("título do Slack é o mesmo do relatório e não repete o corpo", () => {
  assert.equal(textoDoAviso(modelo()), "PR #242 — chore(ci): relatório único por run");
  assert.match(textoDoAviso(modelo({ pr: null })), /^ci — chore\/ci-centralizacao-proposta/);
  assert.ok(textoDoAviso(modelo({ pr: null })).startsWith("ci — "), "sem PR o título usa workflow e ref");

  const texto = textoDoAviso(modelo());
  assert.doesNotMatch(texto, /pg \/ runner|Jobs|Cobertura|MTTR/, "o título não repete as seções");

  const longo = modelo({ pr: { ...dados().pr, titulo: "t".repeat(300) } });
  assert.equal(textoDoAviso(longo).length, LIMITES.cabecalho, "título longo é cortado no limite, não estoura o payload");
});

test("validador aceita o payload normal e recusa o que o Block Kit não aceita", () => {
  const payload = payloadSlack(modelo());
  assert.equal(validarPayload(payload), payload);

  const muitosBlocos = structuredClone(payload);
  muitosBlocos.attachments[0].blocks = Array.from({ length: LIMITES.blocos + 1 }, () => ({ type: "divider" }));
  assert.throws(() => validarPayload(muitosBlocos), /limite 50/);

  const textao = structuredClone(payload);
  const secaoLonga = textao.attachments[0].blocks.find((bloco) => bloco.type === "section" && bloco.text);
  secaoLonga.text.text = "x".repeat(LIMITES.texto + 1);
  assert.throws(() => validarPayload(textao), /limite 3000/);

  const tituloLongo = structuredClone(payload);
  tituloLongo.text = "x".repeat(LIMITES.cabecalho + 1);
  assert.throws(() => validarPayload(tituloLongo), /título/);

  const semFallback = structuredClone(payload);
  delete semFallback.text;
  assert.throws(() => validarPayload(semFallback), /fallback/);
});

test("assunto enorme estoura o limite e o job falha em vez de postar torto", () => {
  const m = modelo({ commit: { ...dados().commit, assunto: "y".repeat(3100) } });
  assert.throws(() => validarPayload(payloadSlack(m)), /limite 3000/);
});

test("escapar cobre os três caracteres de markup", () => {
  assert.equal(escapar("a & b < c > d"), "a &amp; b &lt; c &gt; d");
});

test("formatarDuracao usa segundos abaixo de um minuto", () => {
  assert.equal(formatarDuracao(0), "0s");
  assert.equal(formatarDuracao(59), "59s");
  assert.equal(formatarDuracao(60), "1m 00s");
  assert.equal(formatarDuracao(832), "13m 52s");
  assert.equal(formatarDuracao(null), "—");
});

const WORKFLOW = `name: ci
on:
  pull_request:
jobs:
  publicar:
    name: publicar no GitHub Pages
    if: github.event_name == 'push'
    runs-on: ubuntu-latest
  build:
    name: construir e publicar
    runs-on: ubuntu-latest
`;

test("motivo do job pulado sai do `if:` do próprio workflow", () => {
  assert.equal(motivoDoJob(WORKFLOW, "publicar no GitHub Pages"), "github.event_name == 'push'");
  assert.equal(motivoDoJob(WORKFLOW, "construir e publicar"), null, "job sem `if:` não tem motivo");
  assert.equal(motivoDoJob(WORKFLOW, "job inexistente"), null);
  assert.equal(motivoDoJob(null, "publicar no GitHub Pages"), null);
});

test("motivosPulados monta o mapa dos nomes pedidos", () => {
  const mapa = motivosPulados(WORKFLOW, ["publicar no GitHub Pages", "construir e publicar"]);
  assert.equal(mapa.get("publicar no GitHub Pages"), "github.event_name == 'push'");
  assert.equal(mapa.get("construir e publicar"), null);
});

// --- Guarda-corpo dos nomes de job do `ci.yml` -------------------------------
//
// `dominioDoJob` agrupa por prefixo do nome exibido, e nome sem prefixo não falha:
// só cai em `### Outros`. Um run antigo renderizou 31 jobs ali, invisíveis no
// relatório. Aqui os nomes saem do próprio `ci.yml` — com `${{ matrix.* }}`
// trocado pelos valores do job, que é o nome que a API devolve — para um job novo,
// com prefixo que ninguém mapeou, reprovar no push.

const CI = resolve(import.meta.dirname, "../../../.github/workflows/ci.yml");

/** Tira aspas só quando elas envolvem o valor inteiro (`'x'`), não as do meio. */
function semAspas(bruto) {
  const texto = String(bruto ?? "").trim();
  const envolvido =
    texto.length >= 2 &&
    ((texto.startsWith("'") && texto.endsWith("'")) || (texto.startsWith('"') && texto.endsWith('"')));
  return envolvido ? texto.slice(1, -1) : texto;
}

/** Valores de cada chave do `matrix:` do job, tanto em `include:` quanto em lista. */
function valoresDaMatriz(bloco) {
  const comeco = bloco.findIndex((linha) => /^ {6}matrix:\s*$/.test(linha));
  if (comeco === -1) return new Map();
  const valores = new Map();
  const guardar = (nome, valor) => {
    const lista = valores.get(nome) ?? [];
    if (!lista.includes(valor)) lista.push(valor);
    valores.set(nome, lista);
  };
  let chave = null;
  for (const linha of bloco.slice(comeco + 1)) {
    // Volta a indentação do job: o bloco `matrix:` acabou.
    if (/^ {0,6}\S/.test(linha)) break;
    if (!linha.trim() || linha.trim().startsWith("#")) continue;
    const par = /^\s+- ([A-Za-z0-9_-]+):\s*(.+?)\s*$/.exec(linha);
    const item = /^\s+- (.+?)\s*$/.exec(linha);
    const inline = /^\s+([A-Za-z0-9_-]+):\s*(.+?)\s*$/.exec(linha);
    const soChave = /^\s+([A-Za-z0-9_-]+):\s*$/.exec(linha);
    if (par) {
      chave = par[1];
      guardar(chave, semAspas(par[2]));
    } else if (inline) {
      chave = inline[1];
      guardar(chave, semAspas(inline[2]));
    } else if (item && chave) {
      guardar(chave, semAspas(item[1]));
    } else if (soChave) {
      chave = soChave[1];
    }
  }
  return valores;
}

/** Troca `${{ matrix.x }}` pelos valores do job; placeholder sem valor fica e reprova. */
function expandirMatriz(nome, valores) {
  let saida = [nome];
  for (const [expressao, chave] of nome.matchAll(/\$\{\{\s*matrix\.([A-Za-z0-9_-]+)\s*\}\}/g)) {
    const candidatos = valores.get(chave);
    if (!candidatos) continue;
    saida = saida.flatMap((atual) => candidatos.map((valor) => atual.split(expressao).join(valor)));
  }
  return saida;
}

/** Nomes exibidos dos jobs do workflow, na ordem do arquivo. */
function nomesDosJobs(yaml) {
  const linhas = String(yaml).split(/\r?\n/);
  const inicio = linhas.findIndex((linha) => /^jobs:\s*$/.test(linha));
  if (inicio === -1) return [];
  const blocos = [];
  for (const linha of linhas.slice(inicio + 1)) {
    const chave = /^ {2}([A-Za-z0-9_-]+):\s*$/.exec(linha);
    if (chave) blocos.push({ id: chave[1], linhas: [] });
    else blocos.at(-1)?.linhas.push(linha);
  }
  return [
    ...new Set(
      blocos.flatMap(({ id, linhas: bloco }) => {
        const declarado = bloco.map((linha) => /^ {4}name:\s*(.+?)\s*$/.exec(linha)).find(Boolean);
        // Job sem `name:` aparece na API com o id: é o nome que o relatório veria.
        return expandirMatriz(semAspas(declarado?.[1] ?? id), valoresDaMatriz(bloco));
      }),
    ),
  ];
}

test("todo job do `ci.yml` cai num domínio: prefixo novo reprova em vez de ir para `Outros`", () => {
  const nomes = nomesDosJobs(readFileSync(CI, "utf8"));
  assert.ok(nomes.length >= 15, `o leitor tirou ${nomes.length} nome(s) do ci.yml`);
  assert.ok(nomes.includes("fmt / wyd-db / ubuntu-latest"), "`${{ matrix.* }}` tem que virar o nome real");
  assert.ok(nomes.includes("wyd-server"), "nome que é só placeholder (matriz `imagem`) tem que resolver");
  assert.ok(
    nomes.includes(JOB_DE_AVISO),
    `\`${JOB_DE_AVISO}\` não existe no ci.yml: o nome do job de aviso envelheceu`,
  );

  // O job de aviso é o único que pode ficar fora dos domínios: ele não entra no relatório.
  const executados = nomes.filter((nome) => nome !== JOB_DE_AVISO);
  const outros = executados.filter((nome) => dominioDoJob(nome) === "Outros");
  assert.deepEqual(outros, [], `job sem prefixo em \`DOMINIOS\` cairia em \`Outros\`: ${outros.join(", ")}`);
  assert.equal(new Set(executados).size, executados.length, "nome repetido esconde um job do relatório");
});
