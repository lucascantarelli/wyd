// A página funciona de dois jeitos: na janela Tauri (IPC real) e aberta sozinha no
// navegador (estado de demonstração). Assim a página inicial é estática e verificável
// sem empacotar o aplicativo.
const IPC = window.__TAURI__ && window.__TAURI__.core ? window.__TAURI__.core.invoke : null;

const DEMO = {
  pasta: "C:\\WYD\\client (demonstração)",
  executavel: "WYD.exe",
  executavel_presente: true,
  config: null,
  modos: [
    { indice: 1, rotulo: "640×480", descricao: "640×480 · 16 bits", largura: 640, altura: 480 },
    { indice: 2, rotulo: "1600×900", descricao: "1600×900 · padrão do desktop", largura: 1600, altura: 900 },
    { indice: 3, rotulo: "1024×768", descricao: "1024×768 · 16 bits", largura: 1024, altura: 768 },
    { indice: 4, rotulo: "1280×1024", descricao: "1280×1024 · 16 bits", largura: 1280, altura: 1024 },
    { indice: 5, rotulo: "1600×1200", descricao: "1600×1200 · 16 bits", largura: 1600, altura: 1200 },
    { indice: 6, rotulo: "640×480", descricao: "640×480 · 32 bits", largura: 640, altura: 480 },
    { indice: 7, rotulo: "800×600", descricao: "800×600 · 32 bits", largura: 800, altura: 600 },
    { indice: 8, rotulo: "1024×768", descricao: "1024×768 · 32 bits", largura: 1024, altura: 768 },
    { indice: 9, rotulo: "1280×1024", descricao: "1280×1024 · 32 bits", largura: 1280, altura: 1024 },
    { indice: 10, rotulo: "1600×1200", descricao: "1600×1200 · 32 bits", largura: 1600, altura: 1200 },
    { indice: 11, rotulo: "3200×2400", descricao: "3200×2400 · 32 bits", largura: 3200, altura: 2400 }
  ],
  integridade: { estado: "ausente", detalhe: "sem manifesto local: nada a conferir", arquivos: 0 },
  avisos: ["Config.bin ausente; o launcher não inventa configuração do cliente"],
  canais: [
    { grupo: 1, canal: 1, endereco: "127.0.0.1", servidor: "WYD" },
    { grupo: 1, canal: 2, endereco: "127.0.0.2", servidor: "WYD" }
  ]
};

const $ = (id) => document.getElementById(id);
let estadoAtual = null;

function definirOcupado(ocupado) {
  const alvo = $("conteudo");
  if (alvo) alvo.setAttribute("aria-busy", ocupado ? "true" : "false");
}

function mensagem(texto, tipo) {
  const alvo = $("status");
  alvo.textContent = texto || "";
  alvo.className = tipo || "";
}

function pintar(estado) {
  estadoAtual = estado;
  const cfg = estado.config;

  $("pasta").textContent = estado.pasta + "  ·  " + estado.executavel;
  $("selo").textContent = estado.executavel_presente ? "cliente encontrado" : "cliente ausente";

  const integridade = estado.integridade || { estado: "ausente", detalhe: "—" };
  const classe = integridade.estado === "ok" ? "ok"
    : (integridade.estado === "divergente" || integridade.estado === "invalido") ? "erro" : "";
  $("integridade").innerHTML = "";
  const etiqueta = document.createElement("span");
  etiqueta.className = "etiqueta " + classe;
  etiqueta.textContent = "integridade: " + integridade.estado;
  $("integridade").appendChild(etiqueta);
  const detalhe = document.createElement("span");
  detalhe.className = "etiqueta";
  detalhe.textContent = integridade.detalhe;
  $("integridade").appendChild(detalhe);
  (estado.avisos || []).forEach((texto) => {
    const aviso = document.createElement("span");
    aviso.className = "etiqueta";
    aviso.textContent = texto;
    $("integridade").appendChild(aviso);
  });

  const listaCanais = $("canais");
  listaCanais.innerHTML = "";
  const canais = estado.canais || [];
  if (canais.length) {
    canais.forEach((canal) => {
      const item = document.createElement("li");
      item.textContent =
        (canal.servidor || "WYD") + " · grupo " + canal.grupo + " · canal " + canal.canal +
        " · " + canal.endereco + ":8281";
      listaCanais.appendChild(item);
    });
  } else {
    const vazio = document.createElement("li");
    vazio.className = "aviso";
    vazio.textContent = "Nenhum canal gravado na pasta do cliente; o launcher sincroniza com o portal ao abrir e ao jogar.";
    listaCanais.appendChild(vazio);
  }

  const seletor = $("modo");
  seletor.innerHTML = "";
  (estado.modos || []).forEach((modo) => {
    const opcao = document.createElement("option");
    opcao.value = String(modo.indice);
    opcao.textContent = modo.descricao || modo.rotulo;
    seletor.appendChild(opcao);
  });
  const controles = [
    "modo", "som", "musica", "brilho", "cursor", "janela", "dxt", "camera-giratoria"
  ];
  if (cfg) {
    seletor.value = String(cfg.modo_video);
    $("modo-rotulo").textContent = cfg.resolucao;
    $("som").value = cfg.som;
    $("musica").value = cfg.musica;
    $("brilho").value = cfg.brilho;
    $("som-valor").textContent = cfg.som;
    $("musica-valor").textContent = cfg.musica;
    $("brilho-valor").textContent = cfg.brilho;
    $("janela").checked = !!cfg.janela;
    $("dxt").checked = !!cfg.dxt;
    $("cursor").value = String(cfg.cursor);
    $("camera-giratoria").checked = !!cfg.camera_giratoria;
  } else {
    seletor.selectedIndex = -1;
    $("modo-rotulo").textContent = "—";
    $("som").value = 0;
    $("musica").value = 0;
    $("brilho").value = 0;
    $("som-valor").textContent = "—";
    $("musica-valor").textContent = "—";
    $("brilho-valor").textContent = "—";
    $("janela").checked = false;
    $("dxt").checked = false;
    $("cursor").value = "1";
    $("camera-giratoria").checked = false;
  }
  controles.forEach((id) => { $(id).disabled = !cfg; });
  $("salvar").disabled = !cfg;

  $("jogar").disabled = !estado.executavel_presente || integridade.estado === "divergente";
  if (!estado.executavel_presente) {
    $("boas-vindas").innerHTML =
      "<strong>Cliente não encontrado.</strong> Coloque os arquivos do WYD nesta pasta para jogar.";
  }
}

async function carregar() {
  definirOcupado(true);
  try {
    const estado = IPC ? await IPC("estado") : DEMO;
    pintar(estado);
  } catch (erro) {
    mensagem("não foi possível ler o estado: " + erro, "erro");
  } finally {
    definirOcupado(false);
  }
}

// Os oito campos que o WYD.exe lê e aplica; o resto do Config.bin é preservado.
// Sem Config.bin válido a tela não inventa valores: o cliente usa o arquivo dele.
function entradaDaTela() {
  if (!estadoAtual || !estadoAtual.config) return null;
  return {
    modo_video: Number($("modo").value),
    som: Number($("som").value),
    musica: Number($("musica").value),
    brilho: Number($("brilho").value),
    janela: $("janela").checked,
    dxt: $("dxt").checked,
    cursor: Number($("cursor").value),
    camera_giratoria: $("camera-giratoria").checked
  };
}

async function salvar() {
  const entrada = entradaDaTela();
  if (!entrada) {
    mensagem("Config.bin ausente ou recusado; nada foi gravado", "erro");
    return;
  }
  try {
    if (IPC) {
      mensagem(await IPC("salvar", { entrada }), "ok");
      await carregar();
    } else {
      DEMO.config = Object.assign({}, DEMO.config, entrada, {
        resolucao: (DEMO.modos.find((m) => m.indice === entrada.modo_video) || {}).rotulo || ""
      });
      DEMO.avisos = [];
      pintar(DEMO);
      mensagem("configuração salva (demonstração)", "ok");
    }
  } catch (erro) {
    mensagem(String(erro), "erro");
  }
}

async function jogar() {
  const entrada = entradaDaTela();
  $("jogar").disabled = true;
  mensagem("aplicando a configuração e abrindo o jogo…");
  try {
    if (IPC) {
      mensagem(await IPC("jogar", { entrada }), "ok");
    } else {
      mensagem("em demonstração: o WYD.exe só abre dentro da janela do launcher", "ok");
    }
  } catch (erro) {
    mensagem(String(erro), "erro");
  } finally {
    $("jogar").disabled = false;
  }
}

function mostrarProgresso(ativo) {
  const barra = $("progresso");
  barra.hidden = !ativo;
  if (!ativo) {
    barra.value = 0;
    barra.removeAttribute("aria-valuetext");
    $("progresso-texto").textContent = "";
  }
}

function pintarProgresso(p) {
  const barra = $("progresso");
  barra.max = Math.max(p.total, 1);
  // A barra conta arquivos concluídos; o texto mostra os bytes do arquivo atual.
  barra.value = Math.max(p.indice - 1, 0);
  const texto =
    p.arquivo + " (" + p.indice + "/" + p.total + ") — " +
    p.recebidos + " de " + p.bytes + " bytes";
  barra.setAttribute("aria-valuetext", texto);
  $("progresso-texto").textContent = texto;
}

async function atualizar() {
  if (!IPC) {
    mensagem("o download do patch só acontece dentro do aplicativo", "erro");
    return;
  }
  $("atualizar").disabled = true;
  $("jogar").disabled = true;
  mostrarProgresso(true);
  mensagem("baixando e aplicando o patch…");
  try {
    mensagem(await IPC("atualizar"), "ok");
  } catch (erro) {
    mensagem("falha ao atualizar: " + erro, "erro");
  } finally {
    $("atualizar").disabled = false;
    mostrarProgresso(false);
    await carregar();
  }
}

$("modo").addEventListener("change", () => {
  const escolhido = (estadoAtual && estadoAtual.modos || []).find(
    (m) => String(m.indice) === $("modo").value
  );
  if (escolhido) $("modo-rotulo").textContent = escolhido.rotulo;
});
[["som", "som-valor"], ["musica", "musica-valor"], ["brilho", "brilho-valor"]].forEach(
  ([campo, alvo]) => {
    $(campo).addEventListener("input", () => { $(alvo).textContent = $(campo).value; });
  }
);
$("salvar").addEventListener("click", salvar);
$("jogar").addEventListener("click", jogar);
$("atualizar").addEventListener("click", atualizar);
if (IPC && window.__TAURI__.event) {
  window.__TAURI__.event.listen("patch-progresso", (evento) => pintarProgresso(evento.payload));
}
$("escolher-pasta").addEventListener("click", async () => {
  if (!IPC) { mensagem("indisponível fora do aplicativo", "erro"); return; }
  try {
    const estado = await IPC("escolher_pasta");
    pintar(estado);
    mensagem("pasta do jogo atualizada", "ok");
  } catch (erro) {
    mensagem("falha ao escolher pasta: " + erro, "erro");
  }
});

carregar();
