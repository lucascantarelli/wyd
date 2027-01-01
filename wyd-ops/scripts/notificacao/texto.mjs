// Render em Markdown do relatório — puro: recebe o modelo, devolve texto.
// É o que vai para `$GITHUB_STEP_SUMMARY`, para o log do job e para o artefato.
//
// O formato é o de uma página de documentação: título, linha de estado, `Métricas`,
// um subtítulo por domínio de jobs e `O que fazer?` no fim.
//
//   1. título: `PR #243 — <título>` quando há PR; sem PR, `<workflow> — <ref>`
//   2. estado: veredito, commit, ref/evento/ator, issue e a contagem de jobs
//   3. `## Métricas`: tempo (pipeline, soma dos jobs, paralelismo), lead time,
//      amostra/falha→próximo verde/verdes e cobertura de linha — números com o
//      significado ao lado, sem tabela; o rótulo diz o que o cálculo mede, não o
//      que ele prometeria medir
//   4. `### <domínio>`: cada job **uma vez**, com tempo e link no próprio nome
//   5. `## O que fazer?`: a conclusão, sem repetir nome de job
//
// A regra do bloco de domínio é a que mata a duplicidade: antes o mesmo job aparecia
// em "mais lentos", em "falhas" e em "pulados".
//
// Job que não casa com prefixo nenhum **não vira domínio**: sai num bloco `Sem
// domínio ❌` depois dos domínios, a linha de aviso fica antes das métricas e a
// conclusão manda mapear o prefixo em vez de dizer "nada a fazer". Nada disso é
// decorativo: o `cli.mjs` sai 1 quando o bloco existe, então o run reprova. O teste
// que lê o `ci.yml` evita que o prefixo novo nasça; o bloco é o que pega o nome que
// só existe em runtime.

/** Duração legível: abaixo de um minuto em segundos, acima em `Xm YYs`. */
export function formatarDuracao(segundos) {
  if (segundos === null || segundos === undefined) return "—";
  if (segundos < 60) return `${segundos}s`;
  const minutos = Math.floor(segundos / 60);
  return `${minutos}m ${String(segundos % 60).padStart(2, "0")}s`;
}

/** Percentual com vírgula decimal, como o resto da documentação em português. */
export function formatarPct(valor) {
  if (valor === null || valor === undefined) return "—";
  return `${String(valor).replace(".", ",")}%`;
}

export const SELO = { sucesso: "✅", falha: "❌" };
export const ESTADO = { sucesso: "Sucesso", falha: "Falha" };

function link(url, texto) {
  return url ? `[${texto}](${url})` : texto;
}

/** `1 job` no singular: o subtítulo do domínio não pode dizer "1 jobs". */
function pluralJobs(total) {
  return total === 1 ? "1 job" : `${total} jobs`;
}

/** Paralelismo com vírgula decimal e o `×` do formato aprovado. */
export function formatarParalelismo(valor) {
  return valor === null ? "—" : `${String(valor).replace(".", ",")}×`;
}

/**
 * Marca do job: ✅ no sucesso, ❌ no que não é sucesso nem pulo, nada sem conclusão.
 * O pulo tem frase própria (`pulado por …`) e não passa por aqui.
 */
export function marcaDoJob(job) {
  if (job.conclusao === "success") return " ✅";
  return job.conclusao ? " ❌" : "";
}

/** Barra de cobertura em 10 blocos: o mesmo desenho no Markdown e no Slack. */
export function barraDeCobertura(pct) {
  const blocos = Math.max(0, Math.min(10, Math.round((Number(pct) / 100) * 10)));
  return `${"█".repeat(blocos)}${"░".repeat(10 - blocos)}`;
}

/** Barra proporcional de duração contra o job mais lento (8 blocos). */
export function barraDeDuracao(segundos, maximo) {
  if (typeof segundos !== "number" || !maximo || maximo <= 0) return "";
  const blocos = Math.max(1, Math.min(8, Math.round((segundos / maximo) * 8)));
  return ` ${"▰".repeat(blocos)}${"▱".repeat(8 - blocos)}`;
}

export function coberturaEmTexto(cobertura) {
  if (!cobertura.length) return "—";
  return cobertura
    .map(
      (item) =>
        `${item.crate} ${formatarPct(item.pct)} ${barraDeCobertura(item.pct)}${item.escopo ? ` (${item.escopo})` : ""}`,
    )
    .join(" · ");
}

/** Linha única do job: nome (com log), tempo, marca e barra contra o job mais lento. */
function linhaDoJob(job, maxSegundos) {
  if (job.conclusao === "skipped") {
    return `• ${link(job.url, job.nome)} — pulado${job.motivo ? ` por \`${job.motivo}\`` : ""}`;
  }
  return `• ${link(job.url, job.nome)} — ${formatarDuracao(job.segundos)}${marcaDoJob(job)}${barraDeDuracao(job.segundos, maxSegundos)}`;
}

/**
 * Linha de aviso quando algum job ficou fora dos domínios; `null` quando todos casaram.
 *
 * `negrito` é parâmetro porque Markdown usa `**` e o Slack usa `*`; a frase é uma só,
 * para os canais não divergirem. Nome de job vai **sem crase** de propósito: a mesma
 * frase serve à anotação do run, que não interpreta Markdown.
 */
export function avisoDeDominio(jobs, { negrito = (texto) => `**${texto}**` } = {}) {
  const fora = (jobs.semDominio?.jobs ?? []).map((job) => job.nome);
  if (!fora.length) return null;
  const quantos = fora.length === 1 ? "1 job ficou" : `${fora.length} jobs ficaram`;
  return `⚠️ ${negrito("Domínio desconhecido:")} ${quantos} fora dos domínios — ${fora.join(", ")}. Mapeie o prefixo em DOMINIOS ou renomeie o job.`;
}

/**
 * A mesma frase sem negrito, para o `::warning::`/`::error::` do run: a anotação do
 * Actions não interpreta Markdown e mostraria o `**` como asterisco literal.
 */
export function anotacaoDeDominio(jobs) {
  return avisoDeDominio(jobs, { negrito: (texto) => texto });
}

export function subtituloDoGrupo(grupo) {
  const partes = [pluralJobs(grupo.jobs.length), formatarDuracao(grupo.segundos)];
  if (grupo.falha) partes.push(`❌ ${grupo.falha}`);
  if (grupo.pulado) partes.push(`⏭️ ${grupo.pulado}`);
  return partes.join(" · ");
}

function acaoEmTexto(jobs, run) {
  if (jobs.falha) {
    const runLink = run.url || run.numero ? ` e o run em ${link(run.url, `#${run.numero ?? "?"}`)}` : "";
    return `${SELO.falha} **${jobs.falha} job(s) falharam.** Abra o link do job marcado com ❌${runLink}.`;
  }
  if (jobs.semDominio) {
    const quantos = jobs.semDominio.jobs.length === 1 ? "1 job ficou" : `${jobs.semDominio.jobs.length} jobs ficaram`;
    return `⚠️ **Domínio a mapear.** Nenhum job falhou, mas ${quantos} sem domínio — o run reprova até o prefixo entrar em \`DOMINIOS\`.`;
  }
  if (jobs.pulado) {
    return `${SELO.sucesso} **Nada a fazer.** Nenhum job falhou; ${jobs.pulado} job(s) pulado(s).`;
  }
  return `${SELO.sucesso} **Nada a fazer.** Todos os ${jobs.ok} jobs passaram.`;
}

/** Título do relatório: o PR identifica melhor que a branch, quando existe. */
export function tituloDoRelatorio(modelo) {
  const { pr, run } = modelo;
  if (pr) return `PR #${pr.numero} — ${pr.titulo ?? ""}`.trim();
  return [modelo.workflow || "ci", run.ref].filter(Boolean).join(" — ");
}

/**
 * Markdown completo do run.
 *
 * @param {ReturnType<import("./modelo.mjs").montarModelo>} modelo
 */
export function markdown(modelo) {
  const { run, commit, pr, issue, tempo, jobs, dora, cobertura } = modelo;
  const linhas = [];

  linhas.push(`# ${tituloDoRelatorio(modelo)}`);
  linhas.push("");

  linhas.push(`${SELO[modelo.veredito]} ${ESTADO[modelo.veredito]}`);
  if (commit) {
    const assunto = commit.assunto ? ` — ${commit.assunto}` : "";
    const autor = commit.autor ? ` · \`${commit.autor}\`` : "";
    linhas.push(`📌 Commit \`${(commit.sha ?? "").slice(0, 7)}\`${assunto}${autor}`);
  }
  const contexto = [];
  if (run.ref) contexto.push(`Ref \`${run.ref}\``);
  contexto.push(`Evento \`${run.evento}\``);
  if (modelo.autorDoEvento) contexto.push(`Ator \`${modelo.autorDoEvento}\``);
  linhas.push(`🌿 ${contexto.join(" · ")}`);
  if (issue) {
    const estado = issue.estado ? ` · \`${String(issue.estado).toLowerCase()}\`` : "";
    linhas.push(`🎯 Issue ${link(issue.url, `#${issue.numero}`)}${issue.titulo ? ` — ${issue.titulo}` : ""}${estado}`);
  }
  linhas.push(`🧩 Jobs ${jobs.total} · ✅ ${jobs.ok} · ❌ ${jobs.falha} · ⏭️ ${jobs.pulado}`);
  // Antes das métricas de propósito: é a primeira coisa que a pessoa vê no summary.
  const aviso = avisoDeDominio(jobs);
  if (aviso) linhas.push(aviso);
  linhas.push("");

  linhas.push("## Métricas");
  linhas.push("");
  linhas.push(
    `⏱ **Tempo de pipeline** ${formatarDuracao(tempo.pipelineSegundos)} · 🔋 **Soma dos jobs** ${formatarDuracao(tempo.consumoSegundos)} · ⚡ **Paralelismo** ${formatarParalelismo(tempo.paralelismo)}`,
  );
  linhas.push(
    "_Pipeline: do primeiro job iniciado ao último concluído, sem o job deste aviso — a duração do run na API conta a fila e o aviso, e por isso costuma ser maior. Soma dos jobs: relógio somado de máquina, não minuto faturado (o GitHub arredonda cada job para cima)._",
  );
  if (dora.leadSegundos !== null) {
    const proxy = dora.leadProxy ? " (proxy: commit do PR → aviso)" : "";
    linhas.push(`🧭 **Lead time** ${formatarDuracao(dora.leadSegundos)} · \`${dora.leadCommit ?? "?"}\`${proxy}`);
  }
  const amostra = dora.amostra ? `${dora.falhas} de ${dora.amostra} (${formatarPct(dora.taxa)})` : "—";
  linhas.push(
    `📉 **Falhas na amostra** ${amostra} · 🛠 **Falha → próximo verde** ${formatarDuracao(dora.mttrSegundos)} · 🚀 **Verdes na amostra (7d)** ${dora.amostra ? dora.verdes7 : "—"}`,
  );
  linhas.push(
    "_Amostra: até 30 runs concluídos deste workflow na branch acima, contando este quando ele conclui; falha é só `failure` e `timed_out`. “Falha → próximo verde” é o intervalo desde a última falha que teve verde depois — uma ocorrência, não uma média._",
  );
  linhas.push(`🧮 **Cobertura de linha** ${coberturaEmTexto(cobertura)}`);
  if (modelo.coberturaMedia !== null && modelo.coberturaMedia !== undefined) {
    linhas.push(`📊 **Cobertura média** ${formatarPct(modelo.coberturaMedia)}`);
  }
  if (dora.amostraEscopo === "padrão" && dora.amostraBranch) {
    linhas.push("");
    linhas.push(`_amostra de \`${dora.amostraBranch}\`, porque esta branch não tem histórico._`);
  }
  linhas.push("");

  for (const grupo of jobs.grupos) {
    linhas.push(`### ${grupo.nome}`);
    linhas.push("");
    linhas.push(subtituloDoGrupo(grupo));
    for (const job of grupo.jobs) linhas.push(linhaDoJob(job, tempo.maxJobSegundos));
    linhas.push("");
  }

  // Bloco próprio, fora da lista de domínios: um job sem prefixo não é domínio e
  // não pode ser lido como um. O `❌` no título é a marca de que ele reprova o run.
  if (jobs.semDominio) {
    linhas.push(`### ${jobs.semDominio.nome} ❌`);
    linhas.push("");
    linhas.push(subtituloDoGrupo(jobs.semDominio));
    for (const job of jobs.semDominio.jobs) linhas.push(linhaDoJob(job, tempo.maxJobSegundos));
    linhas.push("");
  }

  linhas.push("## O que fazer?");
  linhas.push("");
  linhas.push(acaoEmTexto(jobs, run));
  linhas.push("");
  const rodape = [
    `Run ${run.url ? link(run.url, `#${run.numero ?? "?"}`) : `#${run.numero ?? "?"}`}`,
    `tentativa ${run.tentativa}`,
    modelo.workflow,
    `${modelo.geradoEm.replace("T", " ").slice(0, 16)} UTC`,
  ].filter(Boolean);
  linhas.push(`_${rodape.join(" · ")}_`);

  return `${linhas.join("\n").trimEnd()}\n`;
}

/** Linha única para o log do job: resume o que foi montado. */
export function linhaDoAviso(modelo) {
  const { tempo, jobs, dora } = modelo;
  const partes = [
    `${jobs.total} jobs`,
    `pipeline ${formatarDuracao(tempo.pipelineSegundos)}`,
    `soma dos jobs ${formatarDuracao(tempo.consumoSegundos)}`,
    `${jobs.falha} falha(s)`,
  ];
  if (dora.amostra) partes.push(`amostra ${dora.falhas}/${dora.amostra}`);
  if (jobs.semDominio) partes.push(`${jobs.semDominio.jobs.length} sem domínio`);
  const veredito = `${SELO[modelo.veredito]} ${[modelo.workflow, ESTADO[modelo.veredito]].filter(Boolean).join(" ")}`;
  return `${veredito} · ${modelo.run.ref} (${partes.join(", ")})`;
}
