# Escopo da 0.1.0 nos oito planos

> Pergunta: "algum dos oito planos de camadas pede funcionalidade fora do escopo da `0.1.0`, e o que foi encontrado?"
> Público: donos dos oito sistemas, arquitetura e produto
> Dono: arquitetura (conferência) — cada achado tem o sistema dono citado
> Base: os oito planos (§5 fases, §7 ambiente, §9 domínio e §10 o que não entra); [`checklist-aceite-donos.md`](checklist-aceite-donos.md) §3; [`wyd-0.1.0.md`](wyd-0.1.0.md) topo; [`wyd-protocol-0.1.0.md`](wyd-protocol/wyd-protocol-0.1.0.md) §9.1; [`programa-de-captura.md`](wyd-client/docs/planos/programa-de-captura.md)
> Revisado em: 2026-12-27

**Estado:** proposta (2026-12-14; revisada em 2026-12-27). Conferência de leitura. Os cinco achados
foram fechados em 2026-12-14 (A3 e A4 no texto dos planos, A1, A2 e A5 pela resposta do dono); nenhum
código foi tocado e nada foi executado. Em 2026-12-27 o dono aprovou o loop jogável completo na
`0.1.0` e reabriu A1 (`G-01`–`G-17` voltam ao loop, em frentes ordenadas — ver §3.1 e
[`GAP_INVENTORY.md`](GAP_INVENTORY.md) §Revisão de 2026-12-27).

## 1. Regra de escopo usada

| Fonte | O que ela fixa |
|---|---|
| `wyd-0.1.0.md`, topo | a `0.1.0` entrega **loop jogável** e operação local/homologação; produção, VPS, contrato, backup e deploy de produção ficam **fora**; `ADR-OPS-0002` vale a partir da `1.1.0` |
| `wyd-0.1.0.md`, topo | a `1.0.0` é o **jogo completo**; desde 2026-12-27 o loop jogável completo (NPCs, lojas, combate, progressão, itens, skills, classes/linhagens e a quest Campo de Treinamento) também é entrega da `0.1.0`, em frentes ordenadas (`GAP_INVENTORY.md` §Revisão de 2026-12-27) |
| `wyd-protocol-0.1.0.md` §9.1 e `programa-de-captura.md` | o fio por família: `0.2.0` login e personagem, `0.3.0` cena e movimento, `0.4.0` combate e habilidades, `0.5.0` inventário e comércio, `0.6.0` quest, evento, guilda e guerra; desde 2026-12-27 esse mapa é referência de captura/golden, não bloqueio de implementação |
| §10 de cada plano | o que aquele plano declara que não entra |

A `0.1.0` do fio é o handshake medido. Onde a captura 7662 não existir, regra e layout são portados do
OpenWYD e marcados `H` (§3.1, revisão de 2026-12-27), sem dados inventados.

## 2. Como a conferência foi feita

Li a §5 (fases), a §7 (ambiente), a §9 (domínio) e a §10 (o que não entra) dos oito planos. Comparei
cada fase e cada opção de decisão com as quatro fontes da §1. Também li as 25 decisões do checklist,
porque uma opção de decisão pode pedir algo que o plano não pede no texto.

## 3. Achados

| # | Sistema | Onde | O que pede | Por que está fora da `0.1.0` | Gravidade |
|---|---|---|---|---|---|
| A1 | `wyd-core` | §5, fase `C5` | completar G01–G17: guilda, guerra, PK, party, chat, trade, baú, loja, teleporte, colisão, clima, affects, montaria, fadas, eventos, craft, gema | guilda e guerra são família `0.6.0`; combate é `0.4.0`; inventário e comércio são `0.5.0`. São alvo da `1.0.0`, e a `0.1.0` entrega o loop — **superado em 2026-12-27: `G-01`–`G-17` entram no loop da `0.1.0` (ver §3.1)** | alta |
| A2 | `wyd-server` | decisão "Papel do peer A1" do checklist, opção B | tratar o peer A1 como **produção** | produção e deploy de produção estão fora da `0.1.0` (`OPS-04`, 2026-12-06). A opção A, harness de teste, é a que cabe | média |
| A3 | `wyd-protocol` | §10 contra §6 e §8 | a §10 diz "não entra: captura de cliente", mas a §6 declara o e2e `login_do_binario` e a §8 cita `LPRT-03`/`LPRT-06` como prova | a captura é insumo do `wyd-client`, não entrega do protocolo. A §10 e a §6 dizem coisas diferentes sobre o mesmo item | média |
| A4 | `wyd-server` | decisão "As 11 chaves sem `.env.example`" | a escolha "muda o `wyd-ops` e o **checklist de deploy**" | deploy está fora da `0.1.0`; o que a decisão muda é a linha do `.env.example` e o ambiente local/homologação | baixa |
| A5 | `wyd-launcher-ui` | decisão "Telas da primeira versão", opção C | "mais reparo" entre as telas da primeira versão | o launcher declara "servidor de patch novo" fora do escopo (`wyd-launcher` §10). Reparo sem fonte de patch publicada só fecha em homologação | baixa |

Nenhum achado é funcionalidade escondida no código. A1 é o único que muda o tamanho do trabalho; os
outros quatro são redação ou opção de decisão.

### 3.1 O caso de A1 em detalhe

A fase `C5` lista 17 sistemas de jogo. Na leitura de 2026-12-14, nenhum deles tinha família de fio na
`0.1.0`, porque o fio da `0.1.0` era o handshake: combate entra em `0.4.0`; inventário e comércio (loja,
trade, baú) em `0.5.0`; quest, evento, guilda e guerra em `0.6.0`; e chat, party, teleporte, colisão,
clima, affects, montaria, fadas, craft e gema não têm família no mapa. Sem payload provado, a regra
nasceria no servidor sem paridade com o cliente.

O próprio plano se contradizia de forma branda: `C5` dizia "não é uma autorização para implementar
todos os G no mesmo PR", e a §10 diz "não entra: implementação em massa de G01–G17". O nome
"completar G01–G17" podia ser lido como meta da `0.1.0`.

**Fechado em 2026-12-14:** a fase passou a "cobertura do loop" e os sistemas fora do loop foram para
o roadmap da família; a §10 continua valendo.

**Reaberto em 2026-12-27 (decisão do dono):** o escopo do marco volta a ser o **loop jogável completo na
`0.1.0`**: `G-01`–`G-17` entram no loop, entregues em frentes ordenadas (cidade viva → combate/progressão →
personagem completo → classes/linhagens/transformações → quest Campo de Treinamento), com o mapa em
[`GAP_INVENTORY.md`](GAP_INVENTORY.md) §Revisão de 2026-12-27 e o detalhe de servidor em
`wyd-server/lacunas.md` §45. A §10 continua valendo no sentido de não fazer implementação em massa sem
fonte/payload: quando a captura 7662 não existir, a regra/layout é portado do OpenWYD e marcado `H`.
O mapa de famílias do fio (`0.4.0`–`0.6.0`) continua como referência de captura/golden, não como bloqueio
de implementação.

## 4. O que a conferência não achou

| Sistema | Resultado | Evidência |
|---|---|---|
| `wyd-net` | nada fora do escopo | §10 exclui autenticação, banco, combate, mundo, item e chat; a §5 fica em transporte e sessão |
| `wyd-sim` | nada fora do escopo | §10 exclui balanceamento novo, banco, mundo, rede e persistência; `G-16`, `G-17` e `G-20` não são fases do plano |
| `wyd-bots` | nada fora do escopo | §10 exclui carga de produção; a carga é cenário de CI, não de servidor publicado |
| `wyd-launcher` | nada fora do escopo | §10 exclui login CPSock, regra de jogo, servidor de patch novo, painel e protocolo; o assinador roda no fluxo de release que já existe |
| `wyd-launcher-ui` | só a opção A5 | §10 exclui reimplementar manifesto, patch, assinatura, login, combate e portal |
| `wyd-server` | só A2 e A4 | §10 exclui reescrever protocolo, mundo, segunda cópia de regra e a verificação; as fases ficam em login, canal, ECAP, peer, controle e saúde |
| `wyd-protocol` | só A3, que é contradição de texto | §10 exclui socket, sessão, autenticação, gerador novo, captura e regra de jogo |
| `wyd-core` | A1 | §10 exclui rede, SQL, login, protocolo, launcher, portal, balanceamento e G01–G17 em massa |

Os oito planos são de **reorganização**. Nenhum pede tela nova, deploy, hospedagem, backup, TLS,
mTLS, monitoramento externo ou CDN.

## 5. O que fazer com os achados

Todos os cinco achados estão **fechados em 2026-12-14** (A1 reaberto em 2026-12-27, §3.1): A1 e A3
estão no texto dos planos (§3 mostra onde), e A2, A4 e A5 saíram de resposta do dono. O registro de cada resposta está no
[checklist](checklist-aceite-donos.md) §3.1 e no bloco de decisões de aceite do `lacunas.md` de cada
sistema.

## 6. O que esta página não prova

- Nenhum verificação, teste ou build rodou. A conferência é de texto.
- A versão de cada família vem do mapa do protocolo; se o mapa mudar, os achados A1 e A5 mudam.
- A página cobre os oito planos de camadas, não os roadmaps por versão. Um roadmap pode ter escopo
  próprio e mais amplo, e isso não é defeito deste plano.
