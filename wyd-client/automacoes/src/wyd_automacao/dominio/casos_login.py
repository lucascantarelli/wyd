"""Catalogo dos casos de `login/testes-login.ps1` agrupados por conjunto."""

from __future__ import annotations

from dataclasses import dataclass

from wyd_automacao.dominio.login import ESPERADO_TEC, NOME_TEC, quer_conjunto


@dataclass(frozen=True, slots=True)
class CasoLogin:
    """Metadados de uma linha de resultado do legado."""

    id: str
    nome: str
    esperado: str
    conjunto: str
    troca_pin: bool = False


_CASOS_BASE: tuple[CasoLogin, ...] = (
    # Conjunto UI (19 linhas)
    CasoLogin(
        "SEL-01",
        "Grupo WYD exibe canais e botoes da selecao de servidor",
        "Canal, WYD-1, WYD-2, Conectar e Fechar visiveis",
        "ui",
    ),
    CasoLogin(
        "SEL-02",
        "Canal 2 + Conectar abre Login e botao Login valida campos vazios",
        "ID muito curto.",
        "ui",
    ),
    CasoLogin(
        "LOG-02A",
        "Botao Voltar (Login) exibe dialogo de confirmacao",
        "Selecionar outro servidor?",
        "ui",
    ),
    CasoLogin(
        "LOG-02B",
        "Voltar + Confirmar retorna a selecao de servidor",
        "botoes Conectar e Fechar visiveis",
        "ui",
    ),
    CasoLogin(
        "LOG-03",
        "Botao Novo ID exibe dialogo de cadastro",
        "Novo cadastro somente via website. / Gostaria de se cadastrar?",
        "ui",
    ),
    CasoLogin(
        "LOG-04",
        "Botao Confirmar do Novo ID",
        "abre o site de cadastro no navegador padrao",
        "ui",
    ),
    CasoLogin("LOG-05", "Login vazio exibe ID muito curto.", "ID muito curto.", "ui"),
    CasoLogin("LOG-06", "ID curto (3) exibe ID muito curto.", "ID muito curto.", "ui"),
    CasoLogin(
        "LOG-07",
        "Campo ID limita a 12 caracteres (17 digitados)",
        "campo ID mostra abcdefghijkl (12)",
        "ui",
    ),
    CasoLogin("LOG-08", "Validacao ID muito longo", "ID muito longo.", "ui"),
    CasoLogin(
        "LOG-09",
        "ID valido com senha vazia exibe Senha muito curta.",
        "Senha muito curta.",
        "ui",
    ),
    CasoLogin(
        "LOG-10",
        "Senha curta (3) exibe Senha muito curta.",
        "Senha muito curta.",
        "ui",
    ),
    CasoLogin(
        "LOG-11",
        "Campo Senha limita a 10 caracteres (13 digitados)",
        "10 asteriscos visiveis",
        "ui",
    ),
    CasoLogin("LOG-12", "Validacao Senha muito longa", "Senha muito longa.", "ui"),
    CasoLogin(
        "LOG-13",
        "Tecla Enter envia o formulario de Login",
        "ID muito curto.",
        "ui",
    ),
    CasoLogin(
        "LOG-14",
        "Botao Cancelar do dialogo Voltar mantem na tela de Login",
        "dialogo Selecionar outro servidor? + permanencia no Login",
        "ui",
    ),
    CasoLogin(
        "SEL-03",
        "Botao Fechar exibe Deseja sair do jogo? e Cancelar mantem o jogo",
        "dialogo Deseja sair do jogo? + WYD ativo",
        "ui",
    ),
    CasoLogin(
        "SEL-04",
        "Confirmar em Fechar encerra o cliente",
        "WYD.exe encerrado",
        "ui",
    ),
    CasoLogin(
        "UI-TEC",
        "Encerramento e restauracao (UI)",
        "arquivos/WYD.exe originais, processos limpos",
        "ui",
    ),
    # Conjunto recusas (8 linhas: 2 casos x 4)
    CasoLogin(
        "REC-01A",
        "Cliente exibe Usuario ou senha incorretos.",
        "Usuário ou senha incorretos.",
        "recusas",
    ),
    CasoLogin(
        "REC-01S",
        "Servidor recusa credencial e registra o motivo",
        "result=recusado reason=conta_inexistente",
        "recusas",
    ),
    CasoLogin(
        "REC-01B",
        "Cliente exibe Falha ao tentar conectar sem servidor",
        "Falha ao tentar conectar.",
        "recusas",
    ),
    CasoLogin("REC-01TEC", NOME_TEC, ESPERADO_TEC, "recusas"),
    CasoLogin(
        "REC-03A",
        "Cliente exibe Usuario ou senha incorretos.",
        "Usuário ou senha incorretos.",
        "recusas",
    ),
    CasoLogin(
        "REC-03S",
        "Servidor recusa credencial e registra o motivo",
        "result=recusado reason=senha_incorreta",
        "recusas",
    ),
    CasoLogin(
        "REC-03B",
        "Cliente exibe Falha ao tentar conectar sem servidor",
        "Falha ao tentar conectar.",
        "recusas",
    ),
    CasoLogin("REC-03TEC", NOME_TEC, ESPERADO_TEC, "recusas"),
    # Conjunto PIN (19 linhas; +4 com --troca-pin)
    CasoLogin(
        "PIN-01",
        "Tela de PIN abre com teclado 2x5 de digitos unicos",
        "10 glifos lidos (5+5)",
        "pin",
    ),
    CasoLogin(
        "PIN-02",
        "Confirmar com PIN vazio permanece na tela de PIN",
        "teclado continua visivel (10 digitos)",
        "pin",
    ),
    CasoLogin(
        "PIN-03",
        "Voltar no PIN exibe dialogo e Cancelar retorna ao PIN",
        "dialogo Selecionar outro servidor? + teclado 10 digitos",
        "pin",
    ),
    CasoLogin(
        "PIN-04",
        "Validacao de PIN incorreto pelo servidor",
        "servidor registra pin_incorreto, recusa com AccountSecureFail"
        " e cliente permanece na tela de PIN",
        "pin",
    ),
    CasoLogin("PIN-TEC", NOME_TEC, ESPERADO_TEC, "pin"),
    CasoLogin(
        "PIN-05",
        "Handler de AccountSecure (0x0FDE) no CPSock",
        "PIN correto aceito com AccountSecure e selecao liberada sem tolerar 0x0FDE",
        "pin",
    ),
    CasoLogin(
        "CHAR-01",
        "Clicar no personagem abre painel com Conectar e Voltar",
        "painel Personagem/Classe com botoes Conectar e Voltar",
        "pin",
    ),
    CasoLogin(
        "CHAR-02",
        "Botao Voltar do painel de personagem fecha o painel",
        "painel some (sem Conectar)",
        "pin",
    ),
    CasoLogin(
        "CHAR-03",
        "Botao Conectar envia CharacterLogin e servidor registra em_cena",
        "result=em_cena slot=0",
        "pin",
    ),
    CasoLogin(
        "MUNDO-01",
        "Entrada visual no mundo (carregar mapa)",
        "cena do mundo renderizada apos em_cena, sem Fail to Load TileMap",
        "pin",
    ),
    CasoLogin("PIN-SEL-TEC", NOME_TEC, ESPERADO_TEC, "pin"),
    CasoLogin(
        "PIN-06",
        "Botao Alterar do PIN",
        "servidor valida o PIN atual e cliente abre a tela de nova senha",
        "pin",
    ),
    CasoLogin("PIN-ALT-TEC", NOME_TEC, ESPERADO_TEC, "pin"),
    CasoLogin(
        "PIN-07",
        "Botao Cancelar do PIN",
        "Cancelar nao envia 0x0FDE e nao libera o painel sem PIN",
        "pin",
    ),
    CasoLogin(
        "PIN-07B",
        "Cancelar do PIN + clique no personagem reabre o PIN; confirmar abre o painel",
        "PIN fecha no Cancelar, reabre no clique do personagem"
        " e painel Personagem com Conectar abre apos confirmar o PIN",
        "pin",
    ),
    CasoLogin(
        "CHAR-04",
        "Botao Voltar na selecao de personagem exibe dialogo"
        " e Confirmar retorna a selecao de servidor",
        "dialogo + tela de servidores com Conectar",
        "pin",
    ),
    CasoLogin("PIN-CANC-TEC", NOME_TEC, ESPERADO_TEC, "pin"),
    CasoLogin(
        "PIN-08",
        "Voltar no PIN + Confirmar retorna a selecao de servidor",
        "dialogo Selecionar outro servidor? + tela de servidores",
        "pin",
    ),
    CasoLogin("PIN-VOLT-TEC", NOME_TEC, ESPERADO_TEC, "pin"),
    # Opcionais de --troca-pin (4 linhas)
    CasoLogin(
        "PIN-09",
        "Troca real de PIN em tres telas (Alterar)",
        "Alterar com PIN atual (change=0), Alterar na nova senha (sem frame),"
        " Alterar na repeticao (change=1) e selecao aberta",
        "pin",
        troca_pin=True,
    ),
    CasoLogin("PIN-TROCA-TEC", NOME_TEC, ESPERADO_TEC, "pin", troca_pin=True),
    CasoLogin(
        "PIN-10",
        "Restauracao do PIN original pelo fluxo real",
        "Alterar nas tres telas grava o PIN original (mode=alterado change=1) e abre a selecao",
        "pin",
        troca_pin=True,
    ),
    CasoLogin("PIN-REST-TEC", NOME_TEC, ESPERADO_TEC, "pin", troca_pin=True),
    # Conjunto criacao (6 linhas)
    CasoLogin(
        "CRI-01",
        "Criar (linha 1) e selecao de classe abrem o painel Novo Personagem",
        "painel com classe Huntress, campo Nome e botao Criar",
        "criacao",
    ),
    CasoLogin(
        "CRI-02",
        "Botao Cancelar do painel de classe fecha o painel Novo Personagem",
        "painel fecha",
        "criacao",
    ),
    CasoLogin(
        "CRI-03",
        "Botao Voltar da tela de criacao retorna a selecao de personagem",
        "selecao reabre e permite entrar em Criar novamente",
        "criacao",
    ),
    CasoLogin(
        "CRI-04",
        "Botao Criar envia CreateCharacter (0x020F) e persiste o personagem",
        "servidor cria personagem no banco e cliente atualiza a lista",
        "criacao",
    ),
    CasoLogin(
        "CRI-05",
        "Botao Apagar envia DeleteCharacter (0x0211), valida senha e remove o personagem",
        "cliente apaga AutoTeste, servidor responde e banco marca deleted_at; lista atualiza",
        "criacao",
    ),
    CasoLogin("CRI-TEC", NOME_TEC, ESPERADO_TEC, "criacao"),
)

CASOS_LOGIN: tuple[CasoLogin, ...] = _CASOS_BASE
CASOS_POR_ID: dict[str, CasoLogin] = {caso.id: caso for caso in CASOS_LOGIN}


def casos_do_conjunto(conjunto: str, *, troca_pin: bool = False) -> tuple[CasoLogin, ...]:
    """Seleciona as linhas do conjunto, incluindo PIN-09/10 quando pedido."""
    return tuple(
        caso
        for caso in CASOS_LOGIN
        if quer_conjunto(conjunto, caso.conjunto) and (troca_pin or not caso.troca_pin)
    )
