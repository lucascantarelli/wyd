# Login do cliente WYD 7662

Modulo de login da automacao do cliente. Objetivo: abrir launcher/jogo,
selecionar servidor, fazer login, ler e digitar o PIN, validar mensagens reais,
testar botoes, criar personagem e entrar no mundo, registrando limites reais sem
fingir validacoes que o servidor atual nao faz.

## Como executar

Via `executar.sh` (ver `../README.md` para detalhes de ambiente e `.env`):

```bash
# Fluxo completo ate a selecao de personagem
MSYS_NO_PATHCONV=1 wsl.exe -e bash /home/lucas/repositorios/wyd/wyd-client/automacoes/client/executar.sh login/fluxo-login.ps1

# Fluxo por etapa: selecao-servidor | login | pin | personagens (padrao)
MSYS_NO_PATHCONV=1 wsl.exe -e bash /home/lucas/repositorios/wyd/wyd-client/automacoes/client/executar.sh login/fluxo-login.ps1 -Ate pin

# Testes: todos | ui | recusas | pin | criacao
MSYS_NO_PATHCONV=1 wsl.exe -e bash /home/lucas/repositorios/wyd/wyd-client/automacoes/client/executar.sh login/testes-login.ps1 -Conjunto ui
```

Parametros extras de `fluxo-login.ps1`: `-SessionId`, `-Scenario`, `-CaptureRoot`,
`-EvidenciasDir`, `-Usuario`, `-Senha`, `-Pin`, `-SemSalvarEvidencias`
(credenciais por parametro existem so para teste local e nunca sao impressas).
`testes-login.ps1`: `-Conjunto`, `-CaptureRoot`.

Saidas e evidencias ficam em `%LOCALAPPDATA%\WYD\automacoes\evidencias\...`
(relatorios `relatorio.md`/`resultados.json` dos testes, `resumo.json` do fluxo) e
sessoes em `%LOCALAPPDATA%\WYD\automacoes\sessoes\...`; nada vai para o repo.

## Fluxo e telas

Coordenadas relativas a area do cliente 800x600 (origem 3,26 na tela).
A leitura do teclado do PIN usa a area atual da janela do cliente (nao
coordenadas fixas da tela); a validacao de mensagens tenta o OCR de novo por
ate 3 vezes quando a primeira leitura nao confirma o texto.

| Tela / acao | Coordenadas (cliente) | Observacoes |
|---|---|---|
| Launcher | botao JOGAR (automacao `Open-WydJogo`) | abre o cliente 800x600 |
| Selecao de servidor | grupo WYD (317,293), canal1 (432,295), canal2 (432,313) | lista lida por OCR |
| Conectar servidor | (327,482) | entra na tela de Login |
| Fechar servidor | (472,482) | dialogo "Deseja sair do jogo?" |
| Campo ID | (427,273) | limite real de 12 caracteres |
| Campo Senha | (427,296) | limite real de 10 caracteres (trunca) |
| Botao Login | (357,330) | envia credenciais; com sucesso abre o PIN |
| Botao Voltar do Login | (456,330) | volta a selecao de servidor |
| Botao Novo ID | (374,359) | dialogo "Novo cadastro somente via website..." |
| Dialogo Confirmar | (327,358) | confirmar acao |
| Dialogo Cancelar | (444,358) | cancelar acao |
| Teclado do PIN | 2x5 digitos unicos lidos por glifos | OCR do layout confirma 10 digitos |
| PIN Confirmar | (313,381) | envia `AccountSecure` 0x0FDE (32 B); aceite fecha o PIN, recusa com `AccountSecureFail` mantem o PIN e fecha a conexao |
| PIN Cancelar | (394,381) | fecha o PIN sem enviar 0x0FDE; clicar no personagem reabre o PIN |
| PIN Alterar | (476,381) | envia 0x0FDE com o PIN atual; se aceito abre `Insira Nova Senha(2)` sem ir para a selecao |
| PIN Nova senha Alterar | (476,381) | na tela `Insira Nova Senha(2)`, digitar a nova senha e clicar `Alterar` abre `Repita Nova Senha(2)` sem enviar frame; `Confirmar` nessa tela nao avanca nem envia |
| PIN Repetir Alterar | (476,381) | na tela `Repita Nova Senha(2)`, repetir a nova senha e clicar `Alterar` envia 0x0FDE com `change_numeric=1` e a nova senha; o dialogo fecha |
| Voltar inferior | (82,546) | abre dialogo "Selecionar outro servidor?" |
| Modelo Aprendiz | (654,404) | abre painel "Personagem" com Conectar/Voltar |
| Painel Conectar | (572,389) | envia `CharacterLogin`; servidor registra `result=em_cena slot=0` |
| Painel Voltar | (692,388) | fecha o painel |
| Criar (linha 1 vazia) | (82,492) | com slot livre abre a tela de criacao de 4 classes |
| Classe 1 (Huntress) | (192,259) | abre painel "Novo Personagem" |
| Campo Nome | (680,372) | nome do novo personagem |
| Painel Criar | (597,405) | envia `CreateCharacter` 0x020F (36 B) |
| Painel Cancelar | (692,405) | fecha o painel Novo Personagem |
| Modelo slot 2 (AutoTeste) | (315,404) | personagem criado no teste CRI; abre painel com Conectar/Apagar/Voltar |
| Painel Apagar | (82,520) | abre dialogo "Deseja realmente excluir?" (Confirmar em (327,358)) |
| Dialogo Insira Senha | campo (382,290), Confirmar (331,344), Cancelar (438,344) | envia `DeleteCharacter` 0x0211 (44 B) com a senha da conta |

### Passo a passo do fluxo (`fluxo-login.ps1`)

1. Le credenciais do `.env` sem imprimir valores.
2. Abre sessao ECAP com marcas de captura, depois o launcher e o jogo.
3. Seleciona grupo WYD e canal 1, clica Conectar e espera a tela de Login.
4. Marca `credencial-enviada`, preenche ID/Senha e clica Login.
5. Le o teclado do PIN por glifos; marca `handshake_end` ao abrir o PIN e
   `resposta` ao chegar na selecao.
6. Digita o PIN, confirma e espera o teclado fechar; para na selecao de personagem.
7. Encerra com `stop`, fecha cliente, restaura arquivos originais, verifica hashes
   e processos e grava `ficha.md`/`resumo.json`.

Captura valida: `complete=true`, `motivo=stop`, marca `handshake_end`, `c2s>0`,
`s2c>0`, `client_changed=false`, `verify`/`restore` exit 0 e WYD/auxiliares
restaurados. O log do servidor so registra `result=aceito` quando a conexao
termina depois do PIN validado; fechar na tela do PIN sem enviar `0x0FDE` gera
`result=encerrada motivo=io: ...`, por isso o fluxo valida o log depois do `Stop`.
O resumo valida `servidor_aceito` por `result=aceito` e `servidor_accountsecure`
por `event=pin result=ok ... mode=(conferido|cadastrado)`. A linha
`tolerado camada=selecao size=32` era o log do servidor antigo, sem handler de
PIN; ela nao e esperada no CPSock atual.

## Mensagens reais observadas

| Situacao | Mensagem no cliente | Registro no servidor |
|---|---|---|
| Conta inexistente | `Usuário ou senha incorretos.` | `result=recusado ... reason=conta_inexistente` (apos 30 s) |
| Senha incorreta | `Usuário ou senha incorretos.` | `result=recusado ... reason=senha_incorreta` (apos 30 s) |
| ID curto | `ID muito curto.` | nao envia login |
| Senha curta | `Senha muito curta.` | nao envia login |
| Novo ID | `Novo cadastro somente via website. Gostaria de se cadastrar?` | botao Confirmar nao clicado (site externo) |
| Fechar no servidor | `Deseja sair do jogo?` | - |
| Voltar (PIN/selecao) | `Selecionar outro servidor?` | - |
| PIN incorreto | permanece em `Insira Senha(2)` sem mensagem visivel | `event=pin result=refused ... reason=pin_incorreto`, conexao fecha |
| PIN correto | fecha o PIN e mostra a selecao | `event=pin result=ok ... mode=conferido change=0` |
| Alterar com PIN atual correto | abre `Insira Nova Senha(2)` | `event=pin result=ok ... change=0` |
| Nova senha + Alterar + repetir + Alterar | fecha o dialogo e vai para a selecao | `event=pin result=ok ... mode=alterado change=1` |

O servidor mantem o socket aberto por `JANELA_DE_ERRO` (30 s) para o cliente
desenhar a recusa; por isso a linha `result=recusado` so aparece no log ao fim
dessa janela, e o cliente mostra "Usuário ou senha incorretos." apenas nos
primeiros segundos. A mensagem "Falha ao tentar conectar." nao foi reproduzida
neste cenario (nem apos o fechamento do ECAP, nem em novo clique de Login com o
ECAP encerrado).

## Matriz de testes

Suite real em `testes-login.ps1`. O que foi medido e o que falta:

- **Medido em 2026-12-20 19:25:27** (`-Conjunto todos`, scripts atuais),
  relatorio
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\testes-login-20261220-192527\relatorio.md`:
  `total=52 PASS=47 FALHA=0 LIMITE=4 BLOQUEADO=0 NAO_EXECUTADO=1`, `EXIT=0`.
  Por conjunto: `ui` 19 (16 PASS, 2 LIMITE, 1 NAO_EXECUTADO), `recusas` 8
  (6 PASS, 2 LIMITE), `pin` 19 PASS e `criacao` 6 PASS. `MUNDO-01 PASS`:
  `em_cena=True slot=0 tilemap_falha=False visual=True dif=0.773 mean=246.2
  cores=71 escuro=0.026`, com `conectar-em-cena.png`; CRI-04/CRI-05 PASS com
  `AutoTeste` criado, excluido com soft-delete e ausente da tela; sessoes e
  arquivos restaurados. Tentativa anterior de 19:14:09 terminou `EXIT=1` com
  `CRI-ERRO` (`PIN nao abriu`: cliente ficou na tela de Login com ID e senha
  preenchidos, `bytes_c2s=0`, `bytes_s2c=0`); a repeticao passou.
- **Medido em 2026-12-20 17:43:24** (`-Conjunto pin`, servidor com fallback de
  posicao inicial 2096/2096), relatorio
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\testes-login-20261220-174324\relatorio.md`:
  `total=19 PASS=19 FALHA=0 LIMITE=0 BLOQUEADO=0 NAO_EXECUTADO=0`, `EXIT=0`.
  `MUNDO-01 PASS`: `em_cena=True slot=0 tilemap_falha=False visual=True dif=0.78
  mean=245.3 cores=74 escuro=0.028`, com `conectar-em-cena.png` mostrando o mapa,
  o personagem e o HUD; `WYD.log` sem `Fail to Load TileMap`; sessoes e arquivos
  restaurados.
- **Medido em 2026-12-20 16:04:03** (`-Conjunto criacao`), relatorio
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\testes-login-20261220-160403\relatorio.md`:
  `total=6 PASS=6 FALHA=0 LIMITE=0 BLOQUEADO=0 NAO_EXECUTADO=0`,
  com CRI-04/CRI-05 PASS e arquivos/processos restaurados.
- **Medido em 2026-12-20 14:13:52** (historico, antes do fallback de posicao;
  `-Conjunto todos`), relatorio
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\testes-login-20261220-141352\relatorio.md`:
  `total=52 PASS=46 FALHA=0 LIMITE=4 BLOQUEADO=1 NAO_EXECUTADO=1`, `EXIT=0`.
  Por conjunto: `ui` 19 (16 PASS, 2 LIMITE, 1 NAO_EXECUTADO), `recusas` 8
  (6 PASS, 2 LIMITE), `pin` 19 (18 PASS, 1 BLOQUEADO) e `criacao`
  6 (6 PASS). No PIN, PIN-04 valida a recusa com
  `AccountSecureFail` e permanencia na tela de PIN; PIN-05 valida o aceite com
  `AccountSecure` e a selecao liberada; PIN-06 valida o PIN atual pelo Alterar
  e a tela `Insira Nova Senha(2)`; PIN-07/07B confirmam Cancelar sem 0x0FDE,
  selecao local, PIN reaberto no clique do personagem e painel com Conectar
  apos o PIN correto; PIN-08 passou com nova tentativa de clique quando o
  dialogo ainda estava visivel.
- **Medido com os ajustes de OCR/timing (2026-12-20)**: `fluxo-login.ps1 -Ate
  personagens` terminou com `ok=True` e captura completa, evidencia
  `fluxo-login-20261220-091142`.
- **Checagem de aceite do PIN corrigida e medida em 2026-12-20 18:54:32**:
  `fluxo-login.ps1 -Ate personagens` (sessao `fix-accountsecure-20261220-185432`,
  evidencia `fluxo-login-20261220-185434`) terminou
  `ok=True etapa=personagens teclado_pin_lido=True login_aceito=True personagens=True`,
  `servidor_aceito=True`, `servidor_accountsecure=True`, `captura_completa=True`,
  `motivo=stop`, `verify=0`, `restore=0`, `cliente_restaurado=True`,
  `arquivos_originais=True`, `processos_limpos=True`, `duracao_s=40.1`, `EXIT=0`.
  O log do servidor da execucao registrou `event=pin result=ok account=teste01
  mode=conferido change=0` e `result=aceito account=teste01`, sem
  `tolerado camada=selecao size=32`. A execucao anterior
  `rec-next2-20261220-180909` tinha `ok=False` e `servidor_accountsecure=False`
  so por esperar aquela linha antiga, apesar de `personagens=True`,
  `captura_completa=True` e `servidor_aceito=True`.
- **Pendente**: restam os 4 LIMITE e 1 NAO_EXECUTADO documentados abaixo.

### Conjunto `ui` (19 na execucao medida)

- PASS: selecao de servidor (grupo/canais/Conectar/Fechar), dialogo de saida,
  Login/Voltar, dialogo Novo ID, validacoes de ID curto/senha curta, limites de
  campo (ID 12, Senha 10 asteriscos), botoes do teclado do PIN e leitura do
  teclado (10 digitos).
- LIMITE: tentativa de digitar ID/senha alem do limite e inatingivel (campo trunca).
- NAO_EXECUTADO: Confirmar do dialogo Novo ID (abre site externo).

### Conjunto `recusas` (8 na execucao medida)

- PASS: conta inexistente e senha incorreta exibem "Usuário ou senha incorretos.";
  servidor registra `reason=conta_inexistente` / `senha_incorreta`; encerramento
  com `motivo=peer_eof`, `restore=0`, arquivos e processos originais.
- LIMITE: "Falha ao tentar conectar." nao reproduzida apos `peer_eof` nem em novo
  clique de Login sem ECAP.

### Conjunto `pin` (19 na execucao medida)

- PASS: PIN 2x5 abre; Confirmar vazio permanece no PIN; Voltar exibe dialogo e
  Cancelar retorna ao PIN; PIN errado recebe `AccountSecureFail` (log
  `reason=pin_incorreto`), o cliente permanece no PIN sem avancar e a conexao
  fecha; PIN correto e aceito com `AccountSecure` (log `result=ok mode=conferido
  change=0`) e libera a selecao; Alterar com o PIN atual valida no servidor e
  abre `Insira Nova Senha(2)`; Cancelar nao envia 0x0FDE, mostra selecao local e
  o clique no personagem (654,404) reabre o PIN, cuja confirmacao abre o painel
  com Conectar/Voltar; painel do personagem com Conectar/Voltar; Voltar fecha o
  painel; Conectar envia `CharacterLogin`, o servidor registra `em_cena slot=0` e
  a cena do mundo abre visualmente (`MUNDO-01 PASS` em 17:43:24); Voltar na
  selecao de personagem exibe dialogo e Confirmar retorna aos servidores;
  encerramento e restauracao das sessoes (PIN-TEC, PIN-SEL-TEC, PIN-ALT-TEC,
  PIN-CANC-TEC, PIN-VOLT-TEC).
- PASS no mundo (`MUNDO-01`, 19:25:27): `WYD.log` sem `Fail to Load TileMap` e
  `conectar-em-cena.png` mostra o mapa de `Field1616.trn`, o personagem e o HUD,
  com `dif=0.773`, `mean=246.2`, `cores=71`, `escuro=0.026` contra a selecao
  anterior. O personagem legado `Aprendiz` (pos/recall nulos ou 0) recebe
  2096/2096 (`2096 >> 7 = 16`) e o release grava `pos_x=2096, pos_y=2096` no
  banco; `env\Field0000.trn` nao e necessario e nao existe no cliente, que tem
  `Field0101..Field3131`.
- Fluxo real de troca medido em sondas com o cliente 7662 (sessoes
  `pin-novo6-164733`, `pin-novo6-165821` e `pin-volta-165942`, 196 B C->S):
  digitar o PIN atual e clicar `Alterar` envia `AccountSecure` com
  `change_numeric=0` e abre `Insira Nova Senha(2)`; digitar a nova senha e
  clicar `Alterar` abre `Repita Nova Senha(2)` sem enviar frame; repetir a nova
  senha e clicar `Alterar` envia `AccountSecure` com `change_numeric=1` e a
  nova senha. `Confirmar` na tela `Insira Nova Senha(2)` nao avancou nem enviou
  frame; `Cancelar` fecha o dialogo sem 0x0FDE. O CPSock aceita o primeiro
  `change_numeric=0` e processa o segundo `change_numeric=1` na mesma conexao
  (log `event=pin result=ok ... mode=alterado change=1`), mantendo o PIN antigo
  recusado e o novo aceito apos a troca. PIN-06 continua parando em `Insira
  Nova Senha(2)` para nao alterar o PIN da conta compartilhada.

### PIN-07B com servidor que valida `AccountSecure` (medido em 2026-12-20 13:04:50)

Execucao `-Conjunto pin` com o servidor atual, evidencia
`%LOCALAPPDATA%\WYD\automacoes\evidencias\testes-login-20261220-130450`:
`PIN-07B PASS` (`pin_fechado=True`, `pin_reabriu=True`, `pin_confirmado=True`,
`painel_abriu=True`, `total=19 PASS=18 FALHA=0 BLOQUEADO=1`, `EXIT=0`).

Diferenca em relacao ao servidor anterior, sem handler de PIN: o fluxo visual e o
mesmo (Cancelar nao envia 0x0FDE; o clique no personagem reabre o PIN; Confirmar
abre o painel com Conectar/Voltar). Antes, o 0x0FDE enviado ao confirmar o PIN
reaberto era apenas tolerado na selecao, sem validacao. Agora o CPSock valida
esse 0x0FDE: registra `event=pin result=ok account=teste01 mode=conferido
change=0` e nao registra `tolerado camada=selecao size=32`; o painel abriu em
seguida. O frame `result=tolerado camada=pin size=12` continua aparecendo antes
do PIN.

### Conjunto `criacao` (6 na execucao medida)

Conta admin (`WYD_ADMIN_ACCOUNTS[0]`); no estado atual ela ocupa os slots 0 e 1,
entao o primeiro slot livre e o 2.

- Medido em 2026-12-20 14:03:43 (`-Conjunto criacao`, evidencia
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\testes-login-20261220-140343`):
  `total=6 PASS=6 FALHA=0 LIMITE=0 BLOQUEADO=0 NAO_EXECUTADO=0`, `EXIT=0`;
  repetido na execucao completa de 14:13:52 (`testes-login-20261220-141352`),
  com CRI-04/CRI-05 PASS e `total=52 PASS=46 FALHA=0 LIMITE=4 BLOQUEADO=1
  NAO_EXECUTADO=1`; revalidado em 2026-12-20 16:04:03
  (`testes-login-20261220-160403`), `total=6 PASS=6`, CRI-04/CRI-05 PASS e
  arquivos/processos restaurados; repetido em 2026-12-20 19:25:27
  (`testes-login-20261220-192527`), CRI-04/CRI-05 PASS e arquivos/processos
  restaurados.
- PASS CRI-01/02/03: linha 1 vazia abre a criacao; classe Huntress abre painel
  Novo Personagem com Nome/Criar/Cancelar; Cancelar fecha o painel; Voltar
  retorna a selecao e permite reabrir Criar.
- PASS CRI-04: Criar envia `CreateCharacter` (0x020F, 36 B), o CPSock cria
  `AutoTeste` (slot 2, classe 3/Huntress), responde `CNFNewCharacter`
  (0x0110, 856 B, ID 30001) e o cliente volta a selecao; log
  `result=personagem_criado conta=2 slot=2 classe=3`; o banco tem 1 `AutoTeste`
  vivo e nao aparece mais `tolerado camada=selecao size=36`.
- PASS CRI-05: clicar o modelo do slot 2 (315,404) abre o painel com
  `AutoTeste`/Huntress; Apagar (82,520) abre "Deseja realmente excluir?";
  Confirmar (327,358) abre `Insira Senha`; a senha da conta + Confirmar
  (331,344) envia `DeleteCharacter` (0x0211, 44 B), o CPSock responde
  `CNFDeleteCharacter` (0x0112, 856 B, ID 30001) e registra
  `result=personagem_excluido conta=2 slot=2 personagem=AutoTeste`; o banco
  marca `deleted_at` (0 vivos, 1+ soft-deleted) e a tela volta a `Criar/Voltar`
  sem `AutoTeste`. O `released_reason='character_deleted'` da sessao viva e
  coberto pelo teste PostgreSQL `personagem_criacao` do `wyd-db`, porque este
  fluxo do cliente nao seleciona o personagem para entrar em cena.

## Limites e bloqueios conhecidos

1. **PIN no CPSock**: `contas.dev` guarda `login:senha_hash:pin_hash`
   (Argon2id; terceiro campo opcional). O CPSock valida `AccountSecure`
   (0x0FDE): aceite responde `AccountSecure` header-only (12 B, ID 1); PIN
   errado/formato invalido responde `AccountSecureFail` (13 B, motivo no
   trailer) e fecha a conexao; `CharacterLogin`/`CreateCharacter`/`DeleteCharacter`
   antes do PIN tambem sao recusados. Cinco falhas bloqueiam a conta por 600 s
   em memoria; PIN correto zera as falhas. O cliente 7662 nao mostra mensagem de
   erro no PIN recusado: permanece em `Insira Senha(2)` e a conexao fecha. O
   Alterar com o PIN atual valido e aceito (`change_numeric=0`) e abre `Insira
   Nova Senha(2)`; nessa tela o roteiro real usa o botao `Alterar` (nao
   `Confirmar`) para passar por `Repita Nova Senha(2)` sem enviar frame e, ao
   repetir e clicar `Alterar`, envia `change_numeric=1` com a nova senha. O
   CPSock processa as duas etapas na mesma conexao (`mode=alterado change=1`).
   Cancelar nao envia 0x0FDE; o cliente mostra a selecao local,
   reabre o PIN no clique do personagem e so abre o painel depois do PIN
   correto. O CPSock tambem registra `result=tolerado camada=pin size=12` para
   um frame de 12 B ainda nao identificado que o cliente envia antes do PIN;
   ele e tolerado e o fluxo continua.
2. **Criacao/exclusao**: `CreateCharacter` (0x020F) e
   `DeleteCharacter` (0x0211) sao atendidos no CPSock com validacao de slot
   0-3, classe 0-3 e nome CP1252 de 1-15 bytes alfanumerico/`_`/`-`;
   criacao grava `game.character`, os quatro satelites 1:1, o inventario
   inicial completo do `BaseMob` real (equipamento, mochila com quantidades e
   kill mark 547) e a posicao/recall inicial (2096/2096) na mesma transacao;
   exclusao exige a senha da conta e faz soft-delete (`deleted_at`). O mapa
   inicial segue implicito no canal (`0`): `game.character` nao tem `map_id` e
   o catalogo de mapas ainda depende do arquivo de mapa do cliente.
3. **Mapa inicial implicito**: o cliente nao tem `env\Field0000.trn` (tem
   `Field0101..Field3131`); a posicao inicial do canal e `2096/2096`
   (`Field1616.trn`), usada pelo fallback quando `pos_x`/`pos_y` e
   `recall_x`/`recall_y` estao nulos/zerados. `game.character` continua sem
   `map_id` e o catalogo/troca de mapas segue fora desta automacao.
4. **Senha limitada a 10 caracteres** e **ID limitado a 12** pelo proprio campo
   do cliente; entradas maiores sao truncadas.
5. **Novo ID** abre site externo; o botao Confirmar nao e clicado pela automacao.

## Roadmap

- **Troca de PIN pelo cliente 7662**: fluxo real esclarecido e medido em
  sondas (usar `Alterar` nas tres telas; `Confirmar` na tela de nova senha nao
  avanca). Falta automatizar na suite um caso opcional que altere e restaure o
  PIN da conta de teste, cobrindo tambem repeticao divergente.
- **Mensagem de falha de conexao**: reproduzir em cenario controlado (servidor
  fora do ar no momento do Login) a mensagem "Falha ao tentar conectar." e
  transformar o LIMITE de `recusas` em PASS.
- **Cobertura extra**: teclado do PIN via clique em cada digito,
  multiplicidade de personagens e reconexao apos queda do ECAP.

## Creditos

Cliente WYD 7662 (Episode II): propriedade dos seus autores/detentores
(HANBITSOFT e responsaveis pela distribuicao local). Automacao feita para uso
autorizado pelo dono do jogo, mantendo creditos, sem redistribuir binarios ou
arquivos do cliente no repositorio.
