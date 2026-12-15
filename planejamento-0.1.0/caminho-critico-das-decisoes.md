# Caminho crítico das 25 decisões

> Pergunta: "em que ordem os donos devem responder as 25 decisões dos oito planos, e o que cada resposta destrava?"
> Público: donos dos oito sistemas, arquitetura e QA
> Dono: arquitetura (consolidação) — cada decisão continua do dono citado na §3 do checklist
> Base: [checklist de aceite](checklist-aceite-donos.md) §3; [matriz de contratos](matriz-de-contratos-entre-os-oito-planos.md); os oito planos; [revisão dos oito planos](revisao-dos-oito-planos.md)
> Revisado em: 2026-12-14

**Estado:** proposta (2026-12-14). A ordem abaixo é recomendação, não regra. Nada foi executado: nenhum
verificação, teste ou plano rodou. Responder fora de ordem não quebra nada; só deixa trabalho parado.

## 1. Como ler esta página

- **Bloqueia** é a fase do plano que não abre sem a resposta. O valor vem da §3 do checklist.
- **Destrava também** é o que a resposta libera além daquela fase: contrato, teste, e2e ou deploy.
- **Ordem** é a sequência recomendada de resposta. A §4 agrupa a ordem em ondas, para os donos
  responderem em reunião, e não um por vez.
- A página não decide nada. Ela só ordena o que já está proposto na §3 do checklist.

## 2. As duas cadeias

Os oito planos têm duas cadeias de dependência. Elas se encontram em dois pontos: a composição do
mundo no servidor e a lista de canais do launcher.

```
cadeia A (jogo)
  1 captura -> 2 perfil -> 5 routing -> 9 prioridade -> 15 composição -> 22 carga -> 23 primeiro sistema

cadeia B (cliente)
  4 serverlist -> 16 atualização -> 19 chave -> 20 assinador

elos entre as cadeias
  4 serverlist  (server + launcher)
  15 composição (server + core)
```

O caminho crítico é o da cadeia A: ele tem seis elos e passa por quatro donos. A cadeia B é mais
curta, mas começa cedo no launcher (fase `L1`), por isso a decisão `4` vem na primeira onda.

Fora das duas cadeias ficam as decisões de fase final (`24`) e as que só mudam o teste (`17`, `18`).
Elas podem esperar sem travar nada.

## 3. Ordem recomendada

| Ordem | Decisão | Sistema | Bloqueia | Destrava também | Por que nesta posição |
|---|---|---|---|---|---|
| 1 | Captura que fecha o handshake | `wyd-protocol` | `P0` | `P4`, `LPRT-03`, `LPRT-06`, o e2e do server e o cenário dos bots | é a raiz do fio: sem bytes provados, nenhuma fase de protocolo avança e o resto herda a dúvida |
| 2 | Perfil de features por ambiente | `wyd-server` | `R0` | a §7 do plano e o checklist de deploy | define o que o processo liga; toda fase do server assume esse perfil |
| 3 | As 11 chaves do `.env.example` | `wyd-server` | `R0` e deploy | a lista de chaves do `wyd-ops` | anda junto com a `2`; fechada em 2026-12-14, com as 18 linhas no arquivo |
| 4 | Quem publica a lista de canais que o launcher lê | `wyd-server` + `wyd-launcher` | `L1` | o contrato `10` e o teste de `serverlist.bin` | é o primeiro elo da cadeia do cliente e depende do server já ter perfil (`2`) |
| 5 | Dono do `routing` | `wyd-net` + `wyd-server` | `N2` | a fronteira net/server e o contrato `3` | decide se o roteamento é transporte ou sessão; o resto do net depende disso |
| 6 | Unidade monetária | `wyd-sim` | `S1` | a assinatura das fórmulas e os vetores | o core consome o sim; a forma do número precisa vir antes da fase `C2` |
| 7 | Arredondamento de dano | `wyd-sim` | `S2` | as fixtures douradas e o contrato de dano | anda com a `6`; as duas mudam os mesmos vetores |
| 8 | Aprovador da versão do conjunto | `wyd-sim` | `S0` | o versionamento das fórmulas | é barata e fecha a primeira fase do sim; pode ser respondida na mesma reunião |
| 9 | Prioridade de G01–G17 | `wyd-core` | `C1`–`C6` | a ordem de seis fases de uma vez | é a decisão de maior alcance do conjunto: define o roteiro inteiro do core |
| 10 | Política de morte e PK | `wyd-core` + produto | `C3` | a fixture de regressão e, na opção B, uma página do manual | precisa do produto na sala e muda regra de jogador, não só de código |
| 11 | Papel do adaptador em memória | `wyd-core` | `C1` | contrato e teste de integração do adaptador | depende da `9`: só importa depois de saber a ordem das fases |
| 12 | Política de reconexão | `wyd-net` | `N2` | o teste de concorrência em `session/` | é interna ao net e pode vir depois do `routing` (`5`), que muda a mesma fase |
| 13 | Limite de conexões por processo | `wyd-net` + QA | `N3` | `LNET-01` e o teste de carga | o número alimenta a carga dos bots (`22`); QA precisa medir depois |
| 14 | Papel do peer A1 | `wyd-server` | `R4` | a imagem e a fronteira do processo | depende da captura (`1`) para saber o que o peer prova |
| 15 | Ponto de composição do mundo no processo | `wyd-server` + `wyd-core` | `R4` | a dependência `server -> core` e o e2e de processo | é o elo entre as duas cadeias; exige os dois donos e a `1` resolvida |
| 16 | Atualização obrigatória | `wyd-launcher` | `L2` | o fluxo de recusa, o rollback e a decisão da UI | abre a cadeia do cliente depois da `4`; a UI responde junto |
| 17 | Telas da primeira versão | `wyd-launcher-ui` | `U1` | `U2`–`U4` | depende da `16`: a tela de atualização é parte do fluxo |
| 18 | Registro do smoke Windows | `wyd-launcher-ui` | `U6` | a prova da janela | é a última fase da UI; pode esperar a `17` |
| 19 | Origem da chave pública | `wyd-launcher` + segurança | `L3` | os testes de assinatura | segurança precisa entrar; vem antes do assinador (`20`) |
| 20 | Onde roda o assinador | `wyd-launcher` + `wyd-ops` | `L5` | o workflow e a cadeia de confiança | a prática atual já é o assinador no CI (`LLCH-05` fechada); a decisão registra se continua |
| 21 | Cenário real no CI | `wyd-bots` + `wyd-ops` | `B3` | o e2e e a dependência do Compose | o bots joga contra o server; precisa do fio (`1`) e do perfil (`2`) |
| 22 | Perfil de carga aceitável | `wyd-bots` + `wyd-ops` | `B4` | o teste de carga e o job do CI | usa o limite do net (`13`) como teto |
| 23 | Primeiro sistema de `B5` | `wyd-bots` | `B5` | a ordem de `B5`–`B6` | é a última fase do bots; só importa depois da carga |
| 24 | Aprovador da versão pública | `wyd-protocol` + arquitetura | `P5` | a compatibilidade e a assinatura da versão | é a última fase do protocolo e não trava byte nenhum antes dela |
| 25 | Dono e forma dos vetores dourados | `wyd-sim` + `wyd-core` | `S1` e a prova do `C1` | a unicidade do número 250 e a fixture de economia | não trava transporte nem fase inicial; entra na onda 2 pelo tema, não pelo número |

A decisão 25 é a última do número e a primeira por tema: ela muda o mesmo vetor das decisões `6` e
`7` e não bloqueia fase de transporte.

As 25 decisões foram respondidas pelo dono em 2026-12-14; o registro é o §3.1 do
[checklist](checklist-aceite-donos.md). A ordem desta tabela vale para executar as respostas, não
para perguntar de novo.

Fora das 25, oito itens foram decididos pelo dono em 2026-12-14, e a decisão de cada um está no
checklist §7. Os quatro itens de auditoria do mesmo dia (`G-03`, captura, medição do net e marcação
das caixas) também foram respondidos e estão na §9 do checklist; captura e medição seguem só com
entrada pendente do dono. Esta página ordena as 25.

## 4. Ondas de resposta

As ondas existem para marcar quem precisa estar na mesma conversa. Dentro de uma onda, a ordem não
importa.

| Onda | Decisões | Quem senta junto | O que a onda libera |
|---|---|---|---|
| 1 — fio e processo | 1, 2, 3, 4 | protocolo, cliente, server, ops, launcher | as fases `P0`, `R0` e `L1`, e o contrato `10` |
| 2 — regras de domínio | 5, 6, 7, 8, 25 | net, server, sim, core | as fases `N2`, `S0`–`S2` e o roteiro de vetores |
| 3 — core e transporte | 9, 10, 11, 12, 13 | core, produto, net, QA | as fases `C1`–`C6`, `N2`–`N3` e `LNET-01` |
| 4 — composição | 14, 15 | server e core | a fase `R4` e o e2e de processo |
| 5 — cliente | 16, 17, 18, 19, 20 | launcher, UI, segurança, ops | as fases `L2`, `L3`, `L5`, `U1`–`U4`, `U6` |
| 6 — bots e versão | 21, 22, 23, 24 | bots, ops, protocolo, arquitetura | as fases `B3`–`B6` e `P5` |

A onda 1 fecha o aceite de quatro sistemas e é a de maior retorno por reunião. A onda 3 é a mais
longa: seis fases do core dependem dela.

## 5. Por dono

Cada dono vê aqui só a própria fila. A coluna "pode esperar" é a decisão de menor urgência daquele
dono.

| Dono | Decisões | Primeira | Pode esperar |
|---|---|---|---|
| dono do `wyd-protocol` | 1 | 1 | 24, que é da arquitetura |
| dono do `wyd-server` | 2, 3, 4, 14, 15 | 2 | 14, que depende da captura |
| dono do `wyd-net` | 5, 12, 13 | 5 | 13, que depende de medição |
| dono do `wyd-sim` | 6, 7, 8, 25 | 6 | 8, que é barata e pode ir junto |
| dono do `wyd-core` | 9, 10, 11, 15, 25 | 9 | 11, que depende da `9` |
| dono do `wyd-bots` | 21, 22, 23 | 21 | 23, que é a última fase |
| dono do `wyd-launcher` | 4, 16, 17, 18, 19, 20 | 4 | 18, que é a última fase da UI |
| arquitetura | 24 | 24 | ela mesma |
| produto | 10 | 10 | — |
| QA | 13 | 13 | — |
| segurança | 19 | 19 | — |
| `wyd-ops` | 3, 20, 21, 22 | 3 | 21 |

## 6. O que não pode ser respondido sozinho

| Par | Motivo |
|---|---|
| 2 e 3 | as duas mexem na §7 do server; responder uma sem a outra deixa a tabela incoerente |
| 4 e 15 | as duas são contrato entre dois sistemas; cada dono tem metade da resposta |
| 5 e 12 | `routing` e reconexão mudam a mesma fase `N2` e a mesma pasta `session/` |
| 6, 7 e 25 | as três mudam os mesmos vetores dourados |
| 13 e 22 | o limite do net é o teto da carga dos bots |
| 16 e 17 | a política de atualização aparece na tela; responder uma sem a outra cria duas versões da regra |
| 19 e 20 | a origem da chave e o lugar do assinador formam uma cadeia de confiança só |

## 7. Efeito no fecho da rodada

Responder a onda 1 libera as fases `0` de protocolo e server, e a `L1` do launcher. Responder as ondas
1 e 2 libera o primeiro passo de seis dos oito sistemas. Bots e UI começam depois, e isso é esperado.

A rodada fecha pelo critério da §5 do [checklist](checklist-aceite-donos.md): cada decisão precisa de
estado (opção escolhida ou `sem resposta`), não de resposta. Esta página só muda a **ordem** em que se
pergunta; ela não muda o critério de fecho.

## 8. O que esta página não prova

- Nenhum verificação, teste ou build rodou. A ordem é leitura dos planos, não medição de tempo.
- As fases citadas são as dos planos. Se um plano mudar de fase, esta página precisa ser corrigida.
- A ordem não é obrigatória. Um dono pode responder antes da vez dele; só não pode responder no lugar
  de outro dono.
