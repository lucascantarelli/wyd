// Payload do Slack — puro: recebe o modelo, devolve o JSON do Block Kit.
//
// Mesmo formato do resumo em Markdown, adaptado ao que o Block Kit tem: título,
// linha de estado, `Métricas`, um bloco por domínio e `O que fazer?`.
//
// Regras que o aviso antigo quebrava e que aqui viram teste:
//
//   1. **quebra de linha de verdade.** O `"*Ref*\n"` em aspas duplas do bash
//      entregava barra invertida + `n`, e o Slack mostrava `*Ref*\n` literal.
//   2. **escape.** `&`, `<` e `>` são markup do Slack; título e assunto entram como
//      texto, com link só onde o texto é gerado aqui.
//   3. **limites.** 50 blocos, 3000 caracteres por texto, 150 no título e 10 campos
//      por seção. Payload fora do limite é erro, não aviso torto. O bloco de jobs é
//      dividido por tamanho, não por domínio: a matriz `esqueleto` cresce.
//   4. **título uma vez só.** O `text` é o título e o Slack o mostra acima do anexo:
//      por isso não existe bloco `header` com o mesmo texto nem resumo repetido.
//   5. **um job por canal.** Cada job aparece uma vez, no seu domínio, com tempo,
//      link do log e — quando pulado — o motivo.

import {
  ESTADO,
  SELO,
  avisoDeDominio,
  barraDeDuracao,
  coberturaEmTexto,
  formatarDuracao,
  formatarParalelismo,
  formatarPct,
  marcaDoJob,
  subtituloDoGrupo,
  tituloDoRelatorio,
} from "./texto.mjs";

export const LIMITES = { blocos: 50, texto: 3000, cabecalho: 150, campos: 10, blocoSeguro: 2800 };

const COR = { sucesso: "#2eb886", falha: "#cc0000" };

/** Escapa o que o Slack interpreta como markup. */
export function escapar(texto) {
  return String(texto ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
}

function secao(texto) {
  return { type: "section", text: { type: "mrkdwn", text: texto } };
}

/** Linha do job: nome (com log), tempo, marca e barra contra o job mais lento. */
function linhaDoJob(job, maxSegundos) {
  const nome = job.url ? `<${job.url}|${escapar(job.nome)}>` : escapar(job.nome);
  if (job.conclusao === "skipped") {
    return `• ${nome} — pulado${job.motivo ? ` por \`${escapar(job.motivo)}\`` : ""}`;
  }
  return `• ${nome} — ${formatarDuracao(job.segundos)}${marcaDoJob(job)}${barraDeDuracao(job.segundos, maxSegundos)}`;
}

/** Divide o domínio em blocos que cabem nos 3000 caracteres por texto. */
function secoesDoGrupo(grupo, maxSegundos) {
  const blocos = [];
  let atual = `*${escapar(grupo.nome)}*\n${subtituloDoGrupo(grupo)}`;
  for (const job of grupo.jobs) {
    const linha = linhaDoJob(job, maxSegundos);
    if (atual.length + 1 + linha.length > LIMITES.blocoSeguro) {
      blocos.push(secao(atual));
      atual = `*${escapar(grupo.nome)} (continuação)*\n${subtituloDoGrupo(grupo)}`;
    }
    atual += `\n${linha}`;
  }
  blocos.push(secao(atual));
  return blocos;
}

function acaoEmTexto(jobs) {
  if (jobs.falha) return `${SELO.falha} *${jobs.falha} job(s) falharam* — abra o link do job marcado com ❌.`;
  if (jobs.semDominio) {
    const quantos = jobs.semDominio.jobs.length === 1 ? "1 job ficou" : `${jobs.semDominio.jobs.length} jobs ficaram`;
    return `⚠️ *Domínio a mapear.* Nenhum job falhou, mas ${quantos} sem domínio — o run reprova até o prefixo entrar em \`DOMINIOS\`.`;
  }
  if (jobs.pulado) return `${SELO.sucesso} *Nada a fazer.* Nenhum job falhou; ${jobs.pulado} job(s) pulado(s).`;
  return `${SELO.sucesso} *Nada a fazer.* Todos os ${jobs.ok} jobs passaram.`;
}

/**
 * Título do webhook: é o `text` da mensagem, usado na notificação do celular, na
 * busca e na cópia. Fica curto de propósito; contagem aqui apareceria de novo no
 * corpo e pareceria notificação duplicada.
 */
export function textoDoAviso(modelo) {
  return tituloDoRelatorio(modelo).slice(0, LIMITES.cabecalho);
}

/**
 * Payload completo do webhook: título + seções do relatório.
 *
 * @param {ReturnType<import("./modelo.mjs").montarModelo>} modelo
 */
export function payloadSlack(modelo) {
  const { run, commit, issue, tempo, jobs, dora, cobertura } = modelo;

  // Estado — a mesma linha que abre o Markdown.
  const estado = [`${SELO[modelo.veredito]} *${ESTADO[modelo.veredito]}*`];
  if (commit) {
    const assunto = commit.assunto ? ` — ${escapar(commit.assunto)}` : "";
    const autor = commit.autor ? ` · \`${escapar(commit.autor)}\`` : "";
    estado.push(`📌 *Commit* <${commit.url}|${escapar((commit.sha ?? "").slice(0, 7))}>${assunto}${autor}`);
  }
  const contexto = [];
  if (run.ref) contexto.push(`Ref \`${escapar(run.ref)}\``);
  contexto.push(`Evento \`${escapar(run.evento)}\``);
  if (modelo.autorDoEvento) contexto.push(`Ator \`${escapar(modelo.autorDoEvento)}\``);
  estado.push(`🌿 ${contexto.join(" · ")}`);
  if (issue) {
    const situacao = issue.estado ? ` · \`${String(issue.estado).toLowerCase()}\`` : "";
    estado.push(
      `🎯 *Issue* <${issue.url}|#${issue.numero}>${issue.titulo ? ` — ${escapar(issue.titulo)}` : ""}${situacao}`,
    );
  }
  estado.push(`🧩 *Jobs* ${jobs.total} · ✅ ${jobs.ok} · ❌ ${jobs.falha} · ⏭️ ${jobs.pulado}`);

  const blocos = [secao(estado.join("\n"))];

  // Aviso logo depois do estado, antes das métricas: domínio desconhecido não pode
  // passar batido no meio do dashboard.
  const aviso = avisoDeDominio(jobs, { negrito: (texto) => `*${texto}*` });
  if (aviso) blocos.push(secao(escapar(aviso)));

  // Métricas — tempo, DORA e cobertura, com o significado colado no número.
  const metricas = ["*Métricas*"];
  metricas.push(
    `⏱ *Tempo de pipeline* ${formatarDuracao(tempo.pipelineSegundos)} · 🔋 *Soma dos jobs* ${formatarDuracao(tempo.consumoSegundos)} · ⚡ *Paralelismo* ${formatarParalelismo(tempo.paralelismo)}`,
  );
  metricas.push(
    "_Pipeline: do primeiro job iniciado ao último concluído, sem o job deste aviso — a duração do run na API conta a fila e o aviso, e por isso costuma ser maior. Soma dos jobs: relógio somado de máquina, não minuto faturado (o GitHub arredonda cada job para cima)._"
  );
  if (dora.leadSegundos !== null) {
    const proxy = dora.leadProxy ? " (proxy: commit do PR → aviso)" : "";
    metricas.push(`🧭 *Lead time* ${formatarDuracao(dora.leadSegundos)} · \`${dora.leadCommit ?? "?"}\`${proxy}`);
  }
  const amostra = dora.amostra ? `${dora.falhas} de ${dora.amostra} (${formatarPct(dora.taxa)})` : "—";
  metricas.push(
    `📉 *Falhas na amostra* ${amostra} · 🛠 *Falha → próximo verde* ${formatarDuracao(dora.mttrSegundos)} · 🚀 *Verdes na amostra (7d)* ${dora.amostra ? dora.verdes7 : "—"}`,
  );
  metricas.push(
    "_Amostra: até 30 runs concluídos deste workflow na branch acima, contando este quando ele conclui; falha é só failure e timed_out. “Falha → próximo verde” é o intervalo desde a última falha que teve verde depois — uma ocorrência, não uma média._"
  );
  metricas.push(`🧮 *Cobertura de linha* ${coberturaEmTexto(cobertura)}`);
  blocos.push(secao(metricas.join("\n")));

  // Cartão de indicadores: leitura rápida antes da lista de domínios.
  blocos.push({
    type: "section",
    fields: [
      { type: "mrkdwn", text: `*⏱ Pipeline*\n${formatarDuracao(tempo.pipelineSegundos)}` },
      { type: "mrkdwn", text: `*⚡ Paralelismo*\n${formatarParalelismo(tempo.paralelismo)}` },
      { type: "mrkdwn", text: `*🧩 Jobs*\n✅ ${jobs.ok} · ❌ ${jobs.falha} · ⏭️ ${jobs.pulado}` },
      {
        type: "mrkdwn",
        text: `*🧮 Cobertura média*\n${modelo.coberturaMedia === null || modelo.coberturaMedia === undefined ? "—" : formatarPct(modelo.coberturaMedia)}`,
      },
    ],
  });

  // Domínios — a lista única.
  for (const grupo of jobs.grupos) blocos.push(...secoesDoGrupo(grupo, tempo.maxJobSegundos));
  // Sem domínio não é domínio: bloco próprio, depois da lista, com a marca de erro.
  if (jobs.semDominio) {
    blocos.push(...secoesDoGrupo({ ...jobs.semDominio, nome: `${jobs.semDominio.nome} ❌` }, tempo.maxJobSegundos));
  }
  if (!jobs.grupos.length && !jobs.semDominio) blocos.push(secao("—"));

  blocos.push(secao(`*O que fazer?*\n${acaoEmTexto(jobs)}`));
  blocos.push({
    type: "context",
    elements: [
      {
        type: "mrkdwn",
        text: `Run #${run.numero ?? "?"} · tentativa ${run.tentativa} · ${modelo.workflow}${dora.amostraEscopo === "padrão" ? ` · amostra: ${dora.amostraBranch}` : ""} · ${modelo.geradoEm.replace("T", " ").slice(0, 16)} UTC`,
      },
    ],
  });
  blocos.push({
    type: "actions",
    elements: [
      {
        type: "button",
        text: { type: "plain_text", text: "Abrir o run", emoji: true },
        url: run.url,
        style: "primary",
      },
    ],
  });

  return {
    text: textoDoAviso(modelo),
    attachments: [{ color: COR[modelo.veredito], blocks: blocos }],
  };
}

/**
 * Valida o payload contra os limites do Block Kit.
 * Lança `Error` — o job precisa falhar ruidosamente, não postar aviso truncado.
 */
export function validarPayload(payload) {
  const blocos = payload?.attachments?.[0]?.blocks;
  if (!Array.isArray(blocos)) throw new Error("payload sem blocos");
  if (blocos.length > LIMITES.blocos) {
    throw new Error(`payload com ${blocos.length} blocos (limite ${LIMITES.blocos})`);
  }

  const conferirTexto = (texto, onde) => {
    if (typeof texto !== "string") throw new Error(`${onde}: texto ausente`);
    if (texto.length > LIMITES.texto) {
      throw new Error(`${onde}: ${texto.length} caracteres (limite ${LIMITES.texto})`);
    }
  };

  blocos.forEach((bloco, indice) => {
    const onde = `bloco ${indice} (${bloco.type})`;
    if (bloco.type === "header") {
      if (bloco.text.text.length > LIMITES.cabecalho) {
        throw new Error(`${onde}: cabeçalho com ${bloco.text.text.length} caracteres (limite ${LIMITES.cabecalho})`);
      }
      return;
    }
    if (bloco.type === "section") {
      if (bloco.fields) {
        if (bloco.fields.length > LIMITES.campos) {
          throw new Error(`${onde}: ${bloco.fields.length} campos (limite ${LIMITES.campos})`);
        }
        bloco.fields.forEach((item, posicao) => conferirTexto(item.text, `${onde}, campo ${posicao}`));
      }
      if (bloco.text) conferirTexto(bloco.text.text, onde);
      return;
    }
    if (bloco.type === "context") {
      bloco.elements.forEach((item, posicao) => conferirTexto(item.text, `${onde}, elemento ${posicao}`));
      return;
    }
    if (bloco.type === "actions") {
      if (!bloco.elements.length) throw new Error(`${onde}: sem botão`);
      bloco.elements.forEach((item, posicao) => {
        if (!item.url) throw new Error(`${onde}, botão ${posicao}: sem url`);
      });
    }
  });

  if (!payload.text) throw new Error("payload sem texto de fallback");
  if (payload.text.length > LIMITES.cabecalho) {
    throw new Error(`título com ${payload.text.length} caracteres (limite ${LIMITES.cabecalho})`);
  }
  return payload;
}
