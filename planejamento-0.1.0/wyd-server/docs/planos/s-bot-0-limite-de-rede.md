# S-BOT-0 — limite de rede configurável em dev/teste

> **Pergunta:** como aceitar a população de 29 bots CPSock sem mudar o limite medido de
> 10 conexões por IP e 10 por shard em produção? **Público:** `wyd-server`, `wyd-net`, `wyd-ops` e QA
> do `wyd-bots`. **Dono:** `wyd-server` + `wyd-net`; QA do `wyd-bots`. **Base:**
> [`populacao-de-bots-e-ia.md`](../../../wyd-bots/docs/planos/populacao-de-bots-e-ia.md) §5.1 e §8;
> [`lacunas.md`](../../lacunas.md) `LSRV-06`; [`lacunas.md`](../../../wyd-net/lacunas.md) `LNET-05`.
> **Revisado em:** 2027-01-01.
>
> **Estado: implementado e verificado em 2027-01-01 (`V`).** A decisão de 2027-01-01 aceita
> override de dev/teste por ambiente, mantendo `PerfilDeRede::medido()` = 10/10 como padrão.
> Evidência: testes de perfil, configuração e listener em loopback verdes; `cargo fmt --all
> --check` e `git diff --check` sem erro.

## 1. Resultado esperado

Duas variáveis de ambiente no processo `wyd-server` permitem subir o teto de conexões CPSock em
dev/teste; sem elas, o comportamento continua exatamente o medido (`V`:
`crates/wyd-net/src/modelo/perfil.rs::medido()` fixa 10 por IP e 10 por shard, e
`bootstrap/servicos.rs::subir_login` usa `RedeCpsock::medido_com_operacoes`). A prova em loopback
mostra 29 conexões aceitas com o perfil de teste e a 30ª recusada; o perfil padrão continua
recusando a 11ª.

## 2. Variáveis e regras

| Variável | Tipo | Padrão | Efeito | Onde é lida |
|---|---|---|---|---|
| `WYD_SERVER_CPSOCK_MAX_CONEXOES_POR_IP` | inteiro decimal positivo (`usize`) | `10` | teto de conexões simultâneas por IP no listener CPSock | `bootstrap/configuracao.rs` |
| `WYD_SERVER_CPSOCK_MAX_CONEXOES_POR_SHARD` | inteiro decimal positivo (`usize`) | `10` | teto de conexões simultâneas no shard/canal | `bootstrap/configuracao.rs` |

Regras de contrato:

- **Ausente ou vazia** (`var` inexistente ou `""`): usa o padrão medido da variável; as duas
  variáveis são independentes (definir só uma mantém a outra em `10`).
- **Valor inválido** (não numérico, negativo, `0` ou fora de `usize`): o boot falha antes de abrir o
  listener, com log `event=fatal motivo=rede-login campo=<NOME_DA_VARIAVEL>` e `ExitCode::FAILURE`,
  seguindo o padrão de erro de configuração de `bootstrap/configuracao.rs` (`canal_do_ambiente`,
  `chave_de_troca_do_ambiente`). A mensagem nomeia a variável, nunca o valor de segredo; os valores
  aqui não são segredo, mas o nome basta para operar.
- **Padrão preservado:** os valores padrão continuam `10`/`10`; `PerfilDeRede::medido()` e
  `PerfilDeRede::validar()` não mudam. O teste que não define as variáveis observa o limite de 10.
- **Uso:** somente dev/teste (`.env` local e Compose de desenvolvimento). Produção não define as
  variáveis; `.env.example` registra o alerta e o valor padrão. Não há chave de “produção” no
  código: quem garante o padrão em produção é o ambiente sem override, conforme a decisão do dono
  (`AGENTS.md` §9).
- **Um fato, um dono:** o teto e a validação continuam em `wyd-net` (`PerfilDeRede`); o
  `wyd-server` só lê o ambiente e monta o perfil. O Compose e o `.env.example` são de `wyd-ops`,
  com a passagem explícita das duas variáveis nos serviços dos canais 1 e 2.

## 3. Pontos de código (para a implementação)

1. **`crates/wyd-net/src/modelo/perfil.rs`** — adicionar um construtor que parte do perfil medido
   e troca somente os dois tetos, por exemplo
   `PerfilDeRede::com_limites(max_conexoes_por_ip, max_conexoes_por_shard) -> Self`; manter
   `medido()` e `validar()` intactos. `validar()` já reprova campo zero (`V`:
   `perfil_com_campo_nulo_reprova_pelo_nome`). Testes unitários no próprio módulo: padrão 10/10,
   override 29/29 preserva os demais campos e zero reprova pelo nome.
2. **`crates/wyd-server/src/bootstrap/configuracao.rs`** — constantes com os dois nomes de
   variável e leitores/parser puro (função que recebe `Option<&str>` e devolve
   `Result<Option<usize>, String>`), para testar sem disputa de ambiente; leitura final via
   `std::env::var`. O erro de parse cita só a variável assumida.
3. **`crates/wyd-server/src/adaptador/entrada/cpsock/rede.rs`** — promover
   `RedeCpsock::com_perfil_e_operacoes` de privado para `pub(crate)` e remover o atalho antigo
   `medido_com_operacoes`, que ficou sem uso. Não duplicar validação: quem valida é
   `ControleDeConexoes::novo` (`V`: `aplicacao/aceitar_conexao.rs`).
4. **`crates/wyd-server/src/bootstrap/servicos.rs::subir_login`** — trocar
   `RedeCpsock::medido_com_operacoes(...)` por perfil montado com os dois leitores e
   `RedeCpsock::com_perfil_e_operacoes(perfil, ...)`; propagar erro de configuração como falha de
   boot. Os demais campos do perfil continuam os medidos.
5. **`.env.example`** (bloco `WYD_SERVER_*`) — documentar as duas variáveis com `Uso/Formato/Onde`,
   padrão `10`, exemplo comentado de dev/teste (`29`) e aviso de não usar em produção.
6. **`docker-compose.yml`** — nos serviços dos canais 1 e 2, repassar
   `${WYD_SERVER_CPSOCK_MAX_CONEXOES_POR_IP:-}` e
   `${WYD_SERVER_CPSOCK_MAX_CONEXOES_POR_SHARD:-}` (valor vazio chega ao servidor como ausente =
   padrão 10). Não alterar `.github/**` nem CI.

## 4. Testes e provas

| Prova | Onde | O que fixa |
|---|---|---|
| Unitário de `wyd-net` | `modelo/perfil.rs` | `medido()` continua 10/10; `com_limites(29, 29)` muda só os tetos; zero reprova |
| Unitário de configuração | `bootstrap/configuracao.rs` | ausente/vazio = padrão; `"29"` = 29; `"0"`, `"-1"`, `"abc"` = erro citando a variável |
| Listener em loopback — padrão | `adaptador/entrada/cpsock/testes_rede.rs` | com `PerfilDeRede::medido()`, a 11ª conexão é recusada por `TooManyTotal` e a vaga volta ao fechar |
| Listener em loopback — 29 | `adaptador/entrada/cpsock/testes_rede.rs` | com perfil 29/29, 29 conexões ficam abertas (`wyd_net_connections_open` = 29), a 30ª é recusada por `TooManyTotal` (o total é cobrado antes do IP em `dominio/taxa.rs`) e, fechando uma, a próxima é aceita |
| Contrato de ambiente | inspeção de `.env.example` e `docker-compose.yml` | nomes documentados, padrão 10 e passagem nos dois canais |

Os testes de loopback usam o helper existente de `testes_rede.rs` (`subir`, `conectar`,
`espera_conexoes_abertas`), com `PerfilDeRede` de teste; não dependem de PostgreSQL nem de rede
externa. Execução em 2027-01-01 (`V`): `cargo test -p wyd-net perfil` verde;
`cargo test -p wyd-server --lib testes_rede_limites` 2/2 verde;
`cargo test -p wyd-server --lib perfil_de_rede` 2/2 verde; `cargo fmt --all --check` e
`git diff --check` sem erro. A execução local opcional no Compose de dev com 29 bots entra no
aceite da fase `B10`/`B7`, não no teste unitário.

## 5. Critério de aceite

- `cargo test -p wyd-net` e `cargo test -p wyd-server` passam com os testes novos; nenhum teste
  existente de limite muda de valor esperado.
- Sem as variáveis, o listener do `wyd-server` continua em 10/IP e 10/shard; com
  `WYD_SERVER_CPSOCK_MAX_CONEXOES_POR_IP=29` e `WYD_SERVER_CPSOCK_MAX_CONEXOES_POR_SHARD=29`,
  aceita 29 conexões simultâneas em loopback e recusa a 30ª.
- Valores inválidos impedem o boot com log `event=fatal` que nomeia a variável, sem segredo e sem
  listener aberto.
- `.env.example` e `docker-compose.yml` documentam/repassam as duas variáveis; `.github/**` não é
  alterado.
- `LSRV-06` e `LNET-05` podem ser fechadas com a evidência dos testes e do diff; a decisão e a
  redação ficam nestas lacunas donas, não duplicadas no `wyd-bots`.
