# Tela 1 — seleção de servidor (print de referência)

> Pergunta: "como a tela de seleção de servidor do cliente 7662 desenha o grupo e os canais quando o `serverlist.bin` publica dois canais com status local?"
> Público: QA, dono do `wyd-client`, `wyd-launcher`, `wyd-protocol` (segunda leitura)
> Dono: equipe do `wyd-client`
> Base: `planejamento-0.1.0/wyd-client/docs/specs/captura-da-lista-de-servidores.md`; `deprecated/docs/cliente/formatos.md` §4–§4.1; `deprecated/crates/wyd-db/migrations/0029_canal_de_servidor.sql`, `0040_capacidade_canal.sql`, `0041_papel_do_canal.sql`
> Revisado em: 2026-12-03

**Estado:** proposto (2026-12-03) — print medido em uma sessão e um build; a página ainda não passou pelo aceite do sistema.

## 1. O que foi executado

| Item | Valor |
|---|---|
| Data | 2026-12-03, estação do operador |
| Cliente | `WYD.exe`, 2.347.008 B, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8` |
| Sessão de captura | `a1-7662-2026-12-03-r5` (ECAP em `127.0.0.1:8281`, status em `127.0.0.1:80`) |
| Adaptador | `serverlist-7662`: grupo 1, canais 1 e 2 em `127.0.0.1`, célula 0 em `http://127.0.0.1/serv00.htm` |
| Corpo do status | `0\n0\n` (dois contadores, sem vírgula) |
| Print | `tela-01-selecao-de-servidor.png`, 806×629, SHA-256 `f864a8b6f4a2210c30bd8ce37cfbc04b2ed2765a21ce072e956923e667bdc1f1` |

![Tela de seleção de servidor do cliente 7662 com o servidor WYD e os canais WYD-1 e WYD-2](tela-01-selecao-de-servidor.png)

## 2. O que o print mostra (`V`, 2026-12-03)

- A coluna **Servidor** lista **WYD** — o nome do grupo 1 veio do `sn.bin` preservado.
- A coluna **Canal** lista **WYD-1** e **WYD-2** — os dois canais publicados pelo adaptador.
- Os botões `Conectar` e `Fechar` estão desenhados; nenhuma linha aparece como `Inexistente`.
- Não há contador desenhado nas linhas; o corpo publicado foi `0\n0\n`.

## 3. O que este print não prova

- **Não prova login, handshake nem entrada no mundo.** A tela seguinte e o CPSock não foram
  exercitados nesta medição.
- **Não prova o papel `verde`.** O cliente não recebe `role`; no legado, `normal`/`verde` é
  configuração do processo por canal (`0029`, `0040`, `0041`) e só muda PvP, loja pessoal e bônus.
- **Não prova dois hosts distintos.** Nesta sessão os dois canais apontam para `127.0.0.1`; o legado
  usava IPs diferentes (`.3` normal, `.4` verde) e a mesma porta 8281.
- **Não prova contador.** Com zero sessões o valor é `0`; a renderização de número > 0 continua sem
  medição.

## 4. Como repetir

1. Sessão de captura ativa com o adaptador `serverlist-7662` e o ECAP em `127.0.0.1:8281`.
2. Abrir o `WYD.exe` elevado e parar na seleção de servidor.
3. Capturar a janela com o cliente à frente (a captura por `PrintWindow` devolve branco neste build;
   usar a região da tela) e conferir servidor, canais e ausência de `Inexistente`.

O print é conteúdo do cliente, autorizado pelo dono em 2026-12-03 para referência de tela; nenhum
binário, `serverlist.bin` ou `sn.bin` do cliente é versionado (`LCLI-05`).
