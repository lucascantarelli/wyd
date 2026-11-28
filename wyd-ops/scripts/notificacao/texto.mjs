// Render em Markdown do relatório — puro: recebe o modelo, devolve texto.
// É o que vai para `$GITHUB_STEP_SUMMARY`, para o log do job e para o artefato.
//
// O formato é o de uma página de documentação: título, linha de estado, `Métricas`,
// um subtítulo por domínio de jobs e `O que fazer?` no fim.
//
//   1. título: `PR #243 — <título>` quando há PR; sem PR, `<workflow> — <ref>`
//   2. estado: veredito, commit, ref/evento/ator, issue e a contagem de jobs
//   3. `## Métricas`: tempo (pipeline, consumo, paralelismo), lead time, amostra/MTTR/
//      verdes e cobertura — números com o significado ao lado, sem tabela
//   4. `### <domínio>`: cada job **uma vez**, com tempo e link no próprio nome
//   5. `## O que fazer?`: a conclusão, sem repetir nome de job
//
// A regra do bloco de domínio é a que mata a duplicidade: antes o mesmo job aparecia
// em "mais lentos", em "falhas" e em "pulados".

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
export function pluralJobs(total) {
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

export function coberturaEmTexto(cobertura) {
  if (!cobertura.length) return "—";
  return cobertura.map((item) => `${item.crate} ${formatarPct(item.pct)}`).join(" · ");
}

/** Linha única do job: nome (com log), tempo e a marca só quando foge do normal. */
function linhaDoJob(job) {
  if (job.conclusao === "skipped") {
    return `• ${link(job.url, job.nome)} — pulado${job.motivo ? ` por \`${job.motivo}\`` : ""}`;
  }
  return `• ${link(job.url, job.nome)} — ${formatarDuracao(job.segundos)}${marcaDoJob(job)}`;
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
  linhas.push("");

  linhas.push("## Métricas");
  linhas.push("");
  linhas.push(
    `⏱ **Tempo de pipeline** ${formatarDuracao(tempo.pipelineSegundos)} · 🔋 **Consumo de runner** ${formatarDuracao(tempo.consumoSegundos)} · ⚡ **Paralelismo** ${formatarParalelismo(tempo.paralelismo)}`,
  );
  linhas.push("_Pipeline é o relógio do run; consumo é a soma das durações dos jobs._");
  if (dora.leadSegundos !== null) {
    const proxy = dora.leadProxy ? " (proxy: commit do PR → aviso)" : "";
    linhas.push(`🧭 **Lead time** ${formatarDuracao(dora.leadSegundos)} · \`${dora.leadCommit ?? "?"}\`${proxy}`);
  }
  const amostra = dora.amostra ? `${dora.falhas} de ${dora.amostra} (${formatarPct(dora.taxa)})` : "—";
  linhas.push(
    `📉 **Falhas na amostra** ${amostra} · 🛠 **MTTR** ${formatarDuracao(dora.mttrSegundos)} · 🚀 **Runs verdes (7d)** ${dora.amostra ? dora.verdes7 : "—"}`,
  );
  linhas.push(`🧮 **Cobertura** ${coberturaEmTexto(cobertura)}`);
  if (dora.amostraEscopo === "padrão" && dora.amostraBranch) {
    linhas.push("");
    linhas.push(`_amostra de \`${dora.amostraBranch}\`, porque esta branch não tem histórico._`);
  }
  linhas.push("");

  for (const grupo of jobs.grupos) {
    linhas.push(`### ${grupo.nome}`);
    linhas.push("");
    linhas.push(subtituloDoGrupo(grupo));
    for (const job of grupo.jobs) linhas.push(linhaDoJob(job));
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
    `consumo ${formatarDuracao(tempo.consumoSegundos)}`,
    `${jobs.falha} falha(s)`,
  ];
  if (dora.amostra) partes.push(`amostra ${dora.falhas}/${dora.amostra}`);
  const veredito = `${SELO[modelo.veredito]} ${[modelo.workflow, ESTADO[modelo.veredito]].filter(Boolean).join(" ")}`;
  return `${veredito} · ${modelo.run.ref} (${partes.join(", ")})`;
}
