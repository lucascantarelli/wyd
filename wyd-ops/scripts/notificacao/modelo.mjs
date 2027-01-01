// Modelo do relatório de CI — puro de propósito.
//
// Recebe dados já coletados e devolve números e listas; não chama rede, não lê
// arquivo e não olha o relógio (o instante entra por parâmetro). É esta separação
// que permite provar o cálculo com `node --test`, sem GitHub e sem webhook.
//
// Duas grandezas que o aviso antigo confundia:
//
//   - **tempo de pipeline** (`pipelineSegundos`): relógio do run, do primeiro job
//     iniciado ao último concluído. É o tempo que a pessoa esperou.
//   - **consumo de runner** (`consumoSegundos`): soma das durações dos jobs. Com
//     matriz em paralelo a soma fica ~9× maior que o relógio; é minuto de runner
//     gasto, não tempo decorrido. Fica exibida como consumo, com o paralelismo.

/** Nome do job que publica o próprio aviso: ele nunca entra no veredito. */
export const JOB_DE_AVISO = "notificar resultado";

/**
 * Nome do job dentro do reusable `_notificar.yml`. O check do GitHub sai
 * `<chamador> / <este nome>`, então o prefixo — e não a igualdade — identifica o aviso.
 */
export const JOB_DE_AVISO_REUSABLE = "relatorio do run";

/**
 * O nome do check de aviso muda quando o corpo é chamado por `workflow_call`
 * (`notificar resultado / relatorio do run`) e quando ele é lido do próprio reusable
 * (`relatorio do run`). Os três casos são o mesmo job: nenhum entra no veredito.
 */
export function ehJobDeAviso(nome, jobDeAviso = JOB_DE_AVISO) {
  const alvo = String(nome ?? "");
  return (
    alvo === jobDeAviso ||
    alvo === JOB_DE_AVISO_REUSABLE ||
    alvo.startsWith(`${jobDeAviso} / `)
  );
}

/**
 * Nome do bloco dos jobs que não casaram com prefixo nenhum.
 *
 * Não é domínio: existe para o relatório **mostrar** esses jobs — sumir do dashboard
 * seria pior — num bloco próprio, fora da lista, que reprova o run.
 */
export const SEM_DOMINIO = "Sem domínio";

/**
 * Domínios do dashboard, na ordem em que aparecem — não é a ordem do run.
 *
 * O nome do job é a única chave que a API devolve (`jobs[].name`), então o
 * domínio sai de prefixo; não existe mapa paralelo que envelheça quando um job
 * nasce. Nome sem prefixo conhecido não vira domínio: vai para `SEM_DOMINIO`.
 */
export const DOMINIOS = [
  {
    nome: "Código",
    // `verify` é o chamador do reusable `_rust.yml` (check `verify / <crate>`);
    // `stable /` é o `code-stable.yml` (suíte na toolchain stable), outro run que
    // publica o aviso.
    prefixos: [
      "verify",
      "scripts",
      "cobertura",
      "bots /",
      "launcher /",
      "stable /",
      "gate-code",
    ],
  },
  {
    nome: "Banco de dados",
    // `dr /` é o drill de backup/restore (`drill-backup-restore.sh`): sobe um Postgres efêmero,
    // faz `pg_dump`, restaura e confere a contagem. É prova de banco, não de código.
    prefixos: ["pg /", "dr /", "gate-db"],
  },
  { nome: "Documentação", prefixos: ["gate-docs"] },
  {
    nome: "Segurança",
    prefixos: [
      "audit e deny",
      "portal /",
      "revisão de dependência",
      "lint de workflows",
      "gate-security",
    ],
  },
  {
    nome: "Imagem",
    // `frescor das imagens base` é o único job do `images.yml` (o semanal de digest).
    prefixos: ["construir e publicar", "frescor das imagens base", "wyd-server", "wyd-admin", "wyd-portal"],
  },
  { nome: "Publicação", prefixos: ["publicar no GitHub Pages"] },
  // `deriva de rótulo` é o único job do `labels.yml` (sentinela do catálogo de `AREAS`).
  { nome: "Rótulos", prefixos: ["deriva de rótulo"] },
];

/** Domínio de um job pelo nome; `null` quando nenhum prefixo casa. */
export function dominioDoJob(nome) {
  const achado = DOMINIOS.find((dominio) =>
    dominio.prefixos.some((prefixo) => String(nome ?? "").startsWith(prefixo)),
  );
  return achado ? achado.nome : null;
}

/**
 * Agrupa os jobs por domínio, mantendo a ordem de `DOMINIOS` e só os grupos que
 * têm job. Job pulado entra igual: a própria linha do job diz o que o pulou.
 * Job sem prefixo **não** entra aqui: ele não é domínio (ver `SEM_DOMINIO`).
 */
function agruparPorDominio(jobs) {
  const mapa = new Map(DOMINIOS.map((dominio) => [dominio.nome, []]));
  for (const job of jobs) {
    const dominio = dominioDoJob(job.nome);
    if (dominio) mapa.get(dominio).push(job);
  }
  return [...mapa.entries()]
    .filter(([, lista]) => lista.length > 0)
    .map(([nome, lista]) => montarGrupo(nome, lista));
}

/** Nome, jobs, tempo e contagens de um bloco — do domínio e do `Sem domínio`. */
function montarGrupo(nome, lista) {
  // Grupo só de pulados não tem tempo: `null` vira `—`, nunca um `0s` que
  // afirmaria que o domínio rodou em zero segundo.
  const cronometrados = lista.filter((job) => typeof job.segundos === "number");
  return {
    nome,
    jobs: lista,
    segundos: cronometrados.length
      ? cronometrados.reduce((soma, job) => soma + job.segundos, 0)
      : null,
    falha: lista.filter(
      (job) => job.conclusao && job.conclusao !== "success" && job.conclusao !== "skipped",
    ).length,
    pulado: lista.filter((job) => job.conclusao === "skipped").length,
  };
}

const JANELA_VERDE_SEGUNDOS = 7 * 24 * 60 * 60;
const CONCLUSAO_COM_FALHA = new Set(["failure", "timed_out"]);

function paraData(iso) {
  if (!iso) return null;
  const data = new Date(iso);
  return Number.isNaN(data.getTime()) ? null : data;
}

/** Duração em segundos entre dois instantes ISO; `null` quando falta um deles. */
export function duracaoSegundos(inicio, fim) {
  const a = paraData(inicio);
  const b = paraData(fim);
  if (!a || !b) return null;
  const segundos = Math.round((b.getTime() - a.getTime()) / 1000);
  return segundos < 0 ? 0 : segundos;
}

function menorInicio(jobs) {
  return jobs.reduce((menor, job) => (job.inicio < menor ? job.inicio : menor), jobs[0].inicio);
}

function maiorFim(jobs) {
  return jobs.reduce((maior, job) => (job.fim > maior ? job.fim : maior), jobs[0].fim);
}

function arredondar(valor, casas = 1) {
  const fator = 10 ** casas;
  return Math.round(valor * fator) / fator;
}

/**
 * Monta o modelo do relatório.
 *
 * @param {object} dados saída de `coleta.mjs` (run, jobs, evento, commit, amostra, cobertura)
 * @param {{agora?: Date, jobDeAviso?: string}} opcoes
 */
export function montarModelo(dados, { agora = new Date(), jobDeAviso = JOB_DE_AVISO } = {}) {
  const run = dados.run ?? {};
  const todos = dados.jobs ?? [];
  const executados = todos.filter((job) => !ehJobDeAviso(job.nome, jobDeAviso));
  const comTempo = executados
    .map((job) => ({ ...job, segundos: duracaoSegundos(job.inicio, job.fim) }))
    .filter((job) => job.segundos !== null);

  const pipelineSegundos = comTempo.length
    ? duracaoSegundos(menorInicio(comTempo), maiorFim(comTempo)) ?? 0
    : 0;
  const consumoSegundos = comTempo.reduce((soma, job) => soma + job.segundos, 0);
  const paralelismo = pipelineSegundos > 0 ? arredondar(consumoSegundos / pipelineSegundos) : null;

  const ok = executados.filter((job) => job.conclusao === "success");
  const pulados = executados.filter((job) => job.conclusao === "skipped");
  const falhas = executados.filter(
    (job) => job.conclusao && job.conclusao !== "success" && job.conclusao !== "skipped",
  );
  // `grupos` é a lista única do dashboard: cada job uma vez, com status, tempo,
  // link do log e — quando pulado — o motivo. Ordenado do mais lento para o mais
  // rápido dentro do domínio, para o topo de cada grupo já responder "o que pesou".
  const detalhados = executados
    .map((job) => ({
      nome: job.nome,
      conclusao: job.conclusao ?? null,
      // Job pulado não tem duração: mesmo com as duas pontas na API, somar `0s`
      // faria o subtítulo do domínio afirmar um tempo que não existiu.
      segundos: job.conclusao === "skipped" ? null : duracaoSegundos(job.inicio, job.fim),
      url: job.url ?? null,
      motivo: job.motivo ?? null,
    }))
    .sort((a, b) => (b.segundos ?? -1) - (a.segundos ?? -1));
  const grupos = agruparPorDominio(detalhados);
  // Job sem prefixo não é domínio: sai num bloco próprio, fora da lista, e reprova
  // o run. Fica visível justamente para não repetir o run antigo que escondeu 31
  // jobs — nome desconhecido nunca some do dashboard.
  const semPrefixo = detalhados.filter((job) => dominioDoJob(job.nome) === null);
  const semDominio = semPrefixo.length ? montarGrupo(SEM_DOMINIO, semPrefixo) : null;

  const amostra = dados.amostra ?? [];
  const falhasNaAmostra = amostra.filter((r) => CONCLUSAO_COM_FALHA.has(r.conclusao)).length;
  const taxa = amostra.length ? Math.round((falhasNaAmostra / amostra.length) * 100) : null;
  const limiteVerde = new Date(agora.getTime() - JANELA_VERDE_SEGUNDOS * 1000);
  const verdes7 = amostra.filter((r) => {
    const fim = paraData(r.fim);
    return r.conclusao === "success" && fim !== null && fim >= limiteVerde;
  }).length;

  // "Falha → próximo verde" **não** é MTTR: é o intervalo da última falha da
  // amostra até o primeiro run verde depois dela — uma ocorrência, não uma média,
  // e a recuperação é de run, não de serviço. Run cancelado não é incidente e fica
  // de fora dos dois lados; só `failure` e `timed_out` contam como falha.
  const ordenada = [...amostra].sort((a, b) => String(a.fim).localeCompare(String(b.fim)));
  let mttrSegundos = null;
  ordenada.forEach((runAmostra, indice) => {
    if (!CONCLUSAO_COM_FALHA.has(runAmostra.conclusao)) return;
    const proximo = ordenada.slice(indice + 1).find((r) => r.conclusao === "success");
    if (proximo) mttrSegundos = duracaoSegundos(runAmostra.fim, proximo.fim);
  });

  const commit = dados.commit ?? null;
  const dataCommit = paraData(commit?.data);
  const leadSegundos = dataCommit ? Math.max(0, Math.round((agora.getTime() - dataCommit.getTime()) / 1000)) : null;
  const leadProxy = run.evento === "pull_request";

  const cobertura = (dados.cobertura ?? []).filter(
    (item) => Number.isFinite(item.pct) && item.pct > 0,
  );
  const coberturaMedia = cobertura.length
    ? arredondar(cobertura.reduce((soma, item) => soma + item.pct, 0) / cobertura.length)
    : null;
  const maxJobSegundos = detalhados.reduce(
    (maior, job) => (typeof job.segundos === "number" && job.segundos > maior ? job.segundos : maior),
    0,
  );

  return {
    // Job sem domínio reprova o run, e o `notificar` sai 1 por isso: o relatório não
    // pode dizer "Sucesso" num run que o próprio gate barrou.
    veredito: falhas.length > 0 || semDominio ? "falha" : "sucesso",
    workflow: dados.workflow ?? run.workflowName ?? "",
    run: {
      numero: run.numero ?? null,
      tentativa: run.tentativa ?? 1,
      url: run.url ?? null,
      evento: run.evento ?? "",
      ref: run.ref ?? "",
      sha: run.sha ?? null,
    },
    commit,
    pr: dados.pr ?? null,
    issue: dados.issue ?? null,
    autorDoEvento: dados.autor ?? null,
    tempo: {
      pipelineSegundos,
      consumoSegundos,
      paralelismo,
      maxJobSegundos: maxJobSegundos || null,
    },
    jobs: {
      total: executados.length,
      ok: ok.length,
      falha: falhas.length,
      pulado: pulados.length,
      grupos,
      semDominio,
      falhas: falhas.map((job) => ({ nome: job.nome, conclusao: job.conclusao, url: job.url ?? null })),
    },
    dora: {
      amostra: amostra.length,
      amostraBranch: dados.amostraBranch ?? run.ref ?? null,
      amostraEscopo: dados.amostraEscopo ?? "branch",
      falhas: falhasNaAmostra,
      taxa,
      mttrSegundos,
      verdes7,
      leadSegundos,
      leadProxy,
      leadCommit: commit?.sha ? commit.sha.slice(0, 7) : null,
    },
    cobertura,
    coberturaMedia,
    geradoEm: agora.toISOString(),
  };
}
