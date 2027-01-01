# Decisão — spawn pela última cidade e gatilho de `last_city`

> Pergunta: "qual opção o dono aprova para persistência de `last_city`, fonte das cidades, jitter, escopo do `Restart` e gatilho de atualização?"
> Público: dono do produto, `wyd-server`, `wyd-db` e QA
> Dono: equipe do `wyd-server`; aprovação do dono do produto
> Base: [`lacunas.md`](../lacunas.md) §43; [`wyd-db/lacunas.md`](../../wyd-db/lacunas.md) §11; [`ameacas.md`](../../wyd/sistemas/ameacas.md) (`B6`); [`carregamento-e-save.md`](../../wyd-db/docs/specs/fluxos/carregamento-e-save.md); `crates/wyd-server/`; `crates/wyd-db/`
> Revisado em: 2026-12-26

**Estado:** aprovado e implementado (2026-12-23). Resposta do dono: `D1=A, D2=A, D3=A, D4=A, D5=T1`. A captura real do `Restart` no cliente 7662 confirmou o payload antes do handler; a repetição pós-handler com seed da `last_city` (§9) confirmou o mesmo frame C2S e a resposta `Action Effect=1`; a implementação e a prova estão nas §7–§9.

**Revisão (2026-12-25):** o dono decidiu excluir Noatum (`4`) do spawn/retorno de personagem. A tabela mantém as 5 zonas (`CityLimit`) para detecção e teleporte, mas só Armia (`0`), Azran (`1`), Erion (`2`) e Nippleheim (`3`) têm spawn de nascimento (`spawn_de(4) = None`). O servidor grava `last_city` só em `0..=3`, e o `Restart` ignora Noatum como última cidade e como posição atual. O `CHECK 0..4` da `0040` fica aceito para dados legados, mas `last_city=4` é ignorado e cai na posição salva/Armia. As evidências de 2026-12-23 abaixo foram medidas antes desta revisão.

**Revisão (2026-12-26):** o spawn base de Armia (`0`) foi confirmado no cliente real 7662 em `(2096, 2096)` (em frente à casinha), substituindo `(2086, 2093)` da referência OpenWYD (`H`). Em `(2096, 2096)` o Aprendiz aparece na praça e o primeiro passo saiu de `2096,2096` para `2096,2094`; em `(2086, 2093)` fica junto ao monumento luminoso e o clique não gerou passo. O `BaseMob` do cliente 7662 também usa `SPX/SPY=2096/2096`. Evidências reais (`V`): `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\spawn-armia-2096-20261225-2052` (capturas `cliente-a/05-mundo.png`, `06-passo.png`) e `...\spawn-armia-20261225-2046`; os demais spawns e `CityLimit` seguem da referência (`H` para o cliente 7662).

**Níveis:** `V` medido em arquivo/comando em 2026-12-23; `H` hipótese; `P` planejado.

## 1. O que está medido hoje (`V`, 2026-12-23)

| Fato | Evidência |
|---|---|
| `game.character` tem `last_city SMALLINT NULL CHECK (last_city BETWEEN 0 AND 4)` desde a `0040`; `pos_x`/`pos_y` continuam a posição atual (`0029`) e `recall_x`/`recall_y` a Gema Estelar (`0006` §6.1) | `crates/wyd-db/migrations/0040_character_last_city.sql`; `0029`; `0006` |
| A entrada em cena usa `posicao_de_entrada`: com `last_city` válido, o spawn-base da cidade; sem valor, mantém `PersonagemResumo::posicao_inicial()` (posição salva, senão `recall`, senão `(2096, 2096)`); o mesmo ponto alimenta seleção, cena, presença e conversa | `crates/wyd-server/src/dominio/cidade.rs`; `sessao_persistida/mundo.rs`; `crates/wyd-core/src/modelo/personagem.rs` |
| `ChangeCity` (`0x0291`) só registra log; não muda cena, `Merchant` ou posição; o `parm` não é fonte de cidade | `crates/wyd-server/src/adaptador/entrada/cpsock/cidade.rs`; `testes_cidade.rs` |
| `Restart` (`0x0289`) tem payload header-only de 12 B, handler e teste; responde `Action Effect=1` no spawn da última cidade (fallback cidade atual → Armia), sem tocar HP/score/inventário | `crates/wyd-protocol/src/payload/restart.rs`; `crates/wyd-server/src/adaptador/entrada/cpsock/restart.rs`; `dominio/cidade.rs`; `testes_restart.rs` |
| `game.city` tem 4 linhas (`armia`, `azran`, `erion`, `noatun`), sem coordenadas e sem Nippleheim | `crates/wyd-db/seeds/conteudo.sql:18738-18742` |
| A referência OpenWYD usa 5 cidades fixas (`0`–`4`) com `CitySpawnX/Y` e `CityLimitX1/Y1/X2/Y2` | `lacunas.md` §43 (referência; `H` para o cliente 7662) |
| Suíte registrada: 422 testes listados sem `pg` e 442 com `--features pg`; 20 testes de sistema executados em PostgreSQL 17 descartável em 2026-12-23 | `cargo test -p wyd-server -- --list`; `cargo test -p wyd-server --features pg --test sistema` (2026-12-23) |

**Dados da referência (`V` referência; `H` cliente 7662):**

| ID | Cidade | `CityLimit` (inclusivo) | Spawn base |
|---:|---|---|---|
| 0 | Armia | `2052..2171 × 2052..2163` | `(2096, 2096)` (`V`, cliente 7662) |
| 1 | Azran | `2432..2675 × 1672..1767` | `(2494, 1707)` |
| 2 | Erion | `2448..2476 × 1966..2024` | `(2453, 2000)` |
| 3 | Nippleheim | `3605..3690 × 3090..3260` | `(3652, 3122)` |
| 4 | Noatum | `1036..1072 × 1700..1760` | `(1050, 1706)` |

**Nota (revisão 2026-12-25):** Noatum (`4`) permanece na tabela apenas como zona de teleporte; seu ponto-base não é usado como spawn de nascimento nem como retorno.

**Nota (revisão 2026-12-26):** Armia (`0`) usa o spawn real validado no cliente 7662, `(2096, 2096)`; os demais valores de spawn continuam da referência OpenWYD (`H` para o cliente 7662).

**Premissa comum:** `pos_x`/`pos_y` continuam guardando a posição atual e `recall_x`/`recall_y` continua sendo a Gema Estelar. A decisão muda só o ponto de entrada em cena quando houver `last_city` válido.

## 2. D1 — Onde guardar `last_city`?

| Opção | Impacto | Custo | Testes necessários |
|---|---|---|---|
| **A (recomendada)** — coluna `last_city SMALLINT NULL CHECK (last_city BETWEEN 0 AND 4)` em `game.character`, lida/gravada pela porta C4 e exposta em `PersonagemResumo` | O spawn passa a preferir o ponto-base da cidade de `last_city`; `pos_x`/`pos_y` e `recall` ficam separados. Personagem existente nasce com `NULL` e mantém o comportamento atual até o gatilho de D5 preencher o valor. | Médio: 1 migration (up/down) + página de migration; nova operação/porta C4 ou extensão de `SaveCharacterPosition`; SQL de leitura em `personagem/lista.rs`; campo em `PersonagemResumo` (11 construções hoje); regra de entrada; e2e PostgreSQL. | Migration up/down e `CHECK` 0–4/NULL; round-trip C4 e leitura de `PersonagemResumo` (`core_repository.rs`, `personagem_criacao.rs`); entrada com `last_city` presente, `NULL` e inválido; `pos_x`/`pos_y` e `recall` intactos; relogin em PostgreSQL (`sessao_processo_pg.rs`). |
| **B** — derivar de `pos_x`/`pos_y` no login | Zero schema; só reconhece cidade enquanto o jogador está dentro de um retângulo de cidade. Ao sair para campo/dungeon, a última cidade se perde e vale o comportamento atual. | Baixo: só domínio de cidade + regra de entrada; sem migration, C4 ou escrita. | Cidade por posição (limites inclusivos e fora); entrada dentro da cidade usa o spawn base; entrada fora mantém a posição salva; `pos_x`/`pos_y` e `recall` intactos. |

## 3. D2 — Qual é a fonte dos dados das cidades?

| Opção | Impacto | Custo | Testes necessários |
|---|---|---|---|
| **A (recomendada)** — `dominio/cidade.rs` puro no `wyd-server` com as 5 cidades fixas, seus limites e spawns | Regra testável sem banco; IDs 0–4 iguais à referência; sem dependência de `content_version`. Os valores do cliente 7662 continuam `H` até a validação real. | Baixo: 1 módulo puro + testes; passa nas guardas de importação e no teto de 300 linhas. | Tabela das 5 cidades; limites inclusivos (bordas/cantos) e fora; `cidade_em(posicao)` e `spawn_de(0..4)`; ID inválido recusado; guardas de contrato (`tests/qualidade/dominio.rs`, `importacao.rs`). |
| **B** — `content`/`game.city` | Fonte única de conteúdo, mas `game.city` hoje tem 4 linhas sem coordenadas nem Nippleheim; exige ampliar schema/seed e aproxima a decisão de `G-09`/`LCORE-14`/`C5`, fora das fatias atuais. | Alto: migration/DDL, curadoria de seed, `content_version`, porta/adaptador no servidor, testes PostgreSQL e documentação publicada. | Migration e seed com 5 cidades e constraints; leitura pelo servidor; compatibilidade de `content_version`; e2e com PostgreSQL; atualização das páginas publicadas. |

## 4. D3 — Usar jitter no spawn?

| Opção | Impacto | Custo | Testes necessários |
|---|---|---|---|
| **A (recomendada)** — ponto-base `CitySpawnX/Y` sem aleatoriedade nesta fatia | Spawn determinístico e testável; difere do `rand()%15` legado, que fica para política posterior com RNG injetável. | Baixo: constante por cidade; sem RNG. | Para cada cidade, entrada cai exatamente no spawn base; relogin repetido mantém o ponto; coordenadas dentro do `CityLimit`. |
| **B** — jitter imediato | Mais próximo do legado; introduz não determinismo e exige decidir faixa/colisão e RNG injetável. | Médio: abstração de RNG, testes com semente e documentação da política; risco de teste instável se o RNG vazar para o domínio. | RNG com semente gera deslocamento esperado dentro de `0..14`; spawn permanece no `CityLimit`; bordas; repetição com a mesma semente. |

## 5. D4 — Qual é o escopo do `Restart`?

| Opção | Impacto | Custo | Testes necessários |
|---|---|---|---|
| **A (recomendada)** — só reposicionar no spawn da última cidade e enviar `Action Effect=1` | Atende o retorno à cidade sem copiar morte/HP/score/`SendEtc`/clã/capital; `Restart` deixa de ser frame tolerado e ganha payload/handler. | Médio: definir/capturar o payload (formato ainda `H` sem captura do 7662), handler e reutilizar `Action Effect=1`/visibilidade; sem sistemas de morte/clã. | Encode/decode do payload; `Restart` com sessão e personagem; posição final = spawn da cidade; `Action Effect=1` com ID/tick; deltas de visibilidade; sem sessão/personagem não muda estado; nenhuma escrita de HP/score/`SendEtc`. |
| **B** — copiar o legado completo | Depende de morte/HP, score, `SendEtc`, clã e capital, que o servidor atual não tem; atrasa a fatia e amplia o escopo. | Alto: sistemas novos, payloads/capturas e testes de várias áreas; bloqueado por decisões fora de D1–D3. | Testes de morte/HP/score/`SendEtc`, clã e capital, além de captura do 7662; hoje não há base no servidor para eles. |

**Risco de D4 = A (encerrado):** o payload de `Restart` foi confirmado no 7662 (sessão `restart-d4-140110`, §9) como `MSG_STANDARD` header-only de 12 B; o handler foi implementado com o payload real.

## 6. D5 — Qual evento atualiza `last_city`?

D5 só se aplica se **D1 = A**. Com **D1 = B**, a cidade é sempre derivada da posição no login e não há `last_city` persistida.

| Opção | Impacto | Custo | Testes necessários |
|---|---|---|---|
| **T1 (recomendada)** — o servidor atualiza quando um passo (`Action`) ou teleporte aceito deixa o personagem dentro de um `CityLimit`; persiste no release | Independente do cliente; cobre caminhada e teleporte; `last_city` é a última cidade em que o servidor viu o jogador. Sair para campo não apaga o valor; `ChangeCity` e seu `parm` continuam ignorados. | Médio: checagem de 5 retângulos por passo aceito; estado por sessão + persistência no C4/checkpoint; altera `mundo.rs`, `PresencaNoMundo`/presença e testes de concorrência. | Domínio de transição; passo e teleporte para cada cidade atualizam; sair para campo mantém; passo recusado/corpo inválido não atualiza; `ChangeCity` não muda; release grava e relogin usa o spawn; `pos_x`/`pos_y` continua a posição final; concorrência passo/teleporte (`testes_visibilidade/concorrencia_*`). |
| **T2** — atualizar em `ReqTeleport` aceito e em `ChangeCity` recebido, derivando a cidade da posição do servidor | Baixo custo por evento e sem checagem por passo, mas depende de o cliente 7662 enviar `ChangeCity` em toda troca de cidade; hoje isso é `H`. Se o cliente não avisar, `last_city` fica velho. | Baixo/médio: acessar posição/sessão em `cidade.rs`/`teleporte.rs`, estado até o release e validação real no 7662. | `ChangeCity` com posição em cada cidade atualiza e `parm` divergente não importa; fora de cidade mantém; `ReqTeleport` atualiza o destino; recusado/inválido não atualiza; release/relogin; captura real confirma o gatilho. |
| **T3** — atualizar só no release/checkpoint pela posição final | Sem estado de runtime e barato, mas só registra cidade se o logout ocorrer dentro do `CityLimit`; quem visita outra cidade e sai para campo mantém a cidade anterior. | Baixo: calcular no checkpoint/release e gravar junto com a posição; sem alterar handlers de passo/teleporte. | Release dentro de cada cidade atualiza; release fora preserva o valor (ou `NULL`); relogin usa `last_city`; `pos_x`/`pos_y` intactos; integração PostgreSQL. |

## 7. Como aprovar

| Item | Recomendação | Resposta do dono |
|---|---|---|
| D1 — persistência de `last_city` | A | **A (aprovado)** |
| D2 — fonte dos dados das cidades | A | **A (aprovado)** |
| D3 — jitter do spawn | A | **A (aprovado)** |
| D4 — escopo do `Restart` | A | **A (aprovado)** |
| D5 — gatilho de `last_city` | T1 (só com D1 = A) | **T1 (aprovado)** |

## 8. Limites

- A aprovação `D1=A, D2=A, D3=A, D4=A, D5=T1` está registrada em `lacunas.md` §43 e `wyd-db/lacunas.md` §11; a implementação foi feita com TDD e documentação dona atualizada.
- Não houve alteração de CI, `wyd-ops` ou seed; a captura rodou em banco temporário e o dev `wyd` recebeu depois a `0040` pelo runner (schema 40); não houve commit nem push.
- Os valores das 5 cidades do cliente 7662 continuam `H` em geral; a captura de 2026-12-23 prova o frame `Restart` (`0x0289`), não todas as fronteiras de `CityLimit` nem o spawn de cada cidade.
- A captura e o script do cliente ficam fora do repositório, em `%LOCALAPPDATA%\WYD\automacoes\`; nenhum arquivo binário ou captura do cliente foi copiado para o repositório.

## 9. Prova de captura do `Restart` (2026-12-23, `V`)

- **Sessão:** `restart-d4-140110`, com ficha `completa=True`, `motivo=stop`, `verify=0`, `restore=0`, `cliente_restaurado=True`, `arquivos_originais=True`; SHA bruto `9d677884042da4913e962fd446169866741935cf96ec3e207942925e6c128b0a`.
- **Evidências:** `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\restart-d4-20261223-140110` (`03-dialogo.png` com "Retornar para a cidade?"; `04-apos-restart.png` após o clique em Confirmar) e bruto em `...\sessoes\restart-d4-140110\capture.wydcap`.
- **Frame C2S:** `C2S[7] 12 B type=0x0289 id=329 kw=0x83 ck=ok tick=28583`. Plain: `0c0083cc89024901a76f0000` — `Size=12`, `KeyWord=0x83`, `CheckSum=0xcc`, `Type=0x0289`, `ID=0x0149` (329, `client_id`), `Tick=0x00006fa7` (28583). Sem corpo.
- **Contexto no cliente:** o frame sai ~5 s depois de clicar "Confirmar" no diálogo "Retornar para a cidade?" (msgbox id 11) aberto ao clicar no campo morto fora da cidade; depois do envio o cliente fica em `m_cDie=0` e toca animação de level-up aguardando a ação do servidor. O servidor da captura não tinha handler e só registrava `result=tolerado camada=selecao size=12`; o S2C terminou em `0x0165` sem resposta ao `Restart`.
- **Implementação:** payload `Restart` header-only 12 B em `wyd-protocol` (`payload/restart.rs`, `declared_len`); `dominio/cidade.rs::cidade_de_retorno/spawn_de_retorno` com fallback última cidade → cidade atual → Armia; `PresencaNoMundo::ultima_cidade`/`CheckpointPostgres::ultima_cidade`; `SessoesDoCanal::entrar_no_mundo` semeia `last_city` persistida via `PresencaNoMundo::registrar_ultima_cidade`; `SessoesDoCanal::reiniciar_personagem`; handler `cpsock/restart.rs` que valida sessão, personagem em cena e `Restart::decode_checked`, reposiciona no spawn e responde `_MSG_Action` (`Effect=1`, `Speed=2`, `Route=0`, origem/destino) com o mesmo filtro de visibilidade do teleporte, sem tocar HP/score/inventário.
- **Testes:** round-trip/decode e `declared_len` do `Restart`; `spawn_de_retorno` e fallbacks; `reiniciar_personagem` com última cidade e cidade atual; handler com personagem em cena, recusa antes da seleção/corpo inválido e `last_city` persistida semeada antes de sair para o campo; visibilidade com segundo cliente (`Action` + `RemoveMob`); testes de `last_city`/C4/migration já listados em D1/D5 (incluindo o `CHECK` 0–4 direto no banco).
- **Repetição pós-handler/seed (V, 2026-12-23):** sessão `restart-d4-152824`, ficha `completa=True`, `motivo=stop`, `verify=0`, `restore=0`, `cliente_restaurado=True`, `arquivos_originais=True`, `processos_limpos=True`; SHA bruto `f41c733b60da165fce8374a1bba302d649f8c386fc13e306c3b2a1bb9235a277`. Evidências em `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\restart-d4-20261223-152824` e captura em `...\sessoes\restart-d4-152824\capture.wydcap`.
- **Ambiente da repetição:** banco temporário `wyd_captura` (clone do dev + migration 0040) com `last_city=4` (Noatum) no personagem de teste e posição salva anterior `2104,2080` (Armia); banco dev `wyd` intacto e fora da captura. Servidor atual em `127.0.0.1:18281`, relay `127.0.0.1:18290 -> 18281` (ctl 18291), cliente 7662. Ambiente temporário (servidor, relay, `wyd_captura` e papel `captura_game`) removido ao final.
- **Seed e entrada:** `result=em_cena sessao=324 conta=1 personagem=4 slot=0 client_id=324`; o personagem entrou em `1050,1706` (spawn de Noatum), não na posição salva `2104,2080`. Após o release, o banco temporário ficou com `last_city=4` e `pos_x=1050 pos_y=1706`.
- **C2S `Restart` da repetição:** frame de 12 B `type=0x0289 id=324 kw=0xe3 tick=27917`; plain `0c00e3cd890244010d6d0000` — mesmo layout header-only da captura anterior (mudam só KeyWord/CheckSum/ID/Tick). O `03-dialogo.png` mostra "Retornar para a cidade?" e o `04-apos-restart.png` registra o estado após clicar em Confirmar.
- **S2C `Action` da repetição:** `type=0x036c size=52 id=324 kw=0xe3 chk=131 tick=2754242945`, decodificado como `pos_x=1050 pos_y=1706 effect=1 speed=2 target_x=1050 target_y=1706 route=0`; o log do servidor registrou `result=restart sessao=324 pos_x=1050 pos_y=1706 destino_x=1050 destino_y=1706`, sem `tolerado camada=selecao`.
- **Relogin com `last_city` persistida (V, 2026-12-23):** com a `0040` aplicada no dev `wyd` pelo runner (ledger 40), o teste real de processo `sessao_processo_pg::processo_real_recupera_ultima_cidade_persistida_no_relogin` passou: personagem de fixture com `last_city=4` e posição salva `2104,2080` entrou em `1050,1706` no primeiro login; o release persistiu `pos_x=1050 pos_y=1706 last_city=4 version=5`; o relogin reaplicou `1050,1706` e o release final ficou em `version=6`. O teste existente `processo_real_recupera_sessao_checkpoint_e_posicao_no_relogin` também passou. A fixture passou a usar login de 12 bytes porque `MobName` tem 12 bytes no fio; as fixtures temporárias foram removidas. Detalhes da migration em `0040_character_last_city.md` §5.
- **Limite conhecido:** o `Restart` capturado foi o do diálogo manual pós-morte no campo; o gatilho automático de 180 s é regra de produto do dono (2026-12-28, `V` no servidor), não valor da referência, com relógio injetável (`restart::renascer_automatico`); o gatilho real no cliente 7662 não foi capturado (`H`); o timeout ocioso do CPSock é adiado para a sessão morta por `ConexaoDeRede::renovar_ociosidade` em `selecao::manter` até o respawn (loopback `restart::timeout`; sessões vivas mantêm o prazo de 120 s). `ChangeCity` (`0x0291`) continua apenas log.
