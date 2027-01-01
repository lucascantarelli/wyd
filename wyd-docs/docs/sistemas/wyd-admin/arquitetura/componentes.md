> Pergunta: "quais unidades de código o `wyd-admin` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-admin`
> Dono: equipe do wyd-admin

**Estado:** proposto. O crate tem 127 arquivos `.rs` em `src/` (13.756 linhas, maior 284) e 30 em
`tests/` (6.988 linhas), organizados em `dominio`, `aplicacao`, `adaptadores`, `infra` e `bootstrap`
(ADR-ADM-0003); todas as rotas do contrato são atendidas. Em 2026-12-18 o transporte HTTP recebeu
limites de cabeçalho e corpo e prazos de requisição; em 2026-12-19 a escrita da resposta passou a
usar o restante do mesmo prazo total de 5 s e a leitura passou a recusar `Content-Length`
inválido/conflitante/overflow e cabeçalho ou corpo truncados; o fechamento de 2026-12-19 limitou o
listener a 32 conexões simultâneas (a excedente espera vaga na fila do sistema, sem nova tarefa) e
passou a conferir por teste os prazos e limites documentados, inclusive os literais SQL do caminho
`pg` (`statement_timeout` 2 s e `lock_timeout` 1500 ms); o alvo `sistema` passou 97/97 em
PostgreSQL 17 descartável.

## `http`

- **Responsabilidade:** ler a requisição HTTP/1.1, autenticar, validar cabeçalho e corpo, chamar a ação
  e serializar [`Resposta`] com status, corpo JSON e cabeçalhos.
- **API:** `Resposta::{nova, com_cabecalho, repetida, para_wire}`; `avaliar*` para os testes de
  contrato; `avaliar_com_banco` e `avaliar_com_banco_e_controle` para o caminho de produção;
  `servir_com_banco_e_controle` e `servir_com_banco` para o listener; `sondar`/`status_ok` (reexportados
  de `wyd-net`). Os submódulos por assunto cuidam das rotas sem roteador de framework.
- **Invariantes:** `/health` não toca no banco; `/ready` faz `SELECT` real em até 2 s; rota de mutação
  não abre transação antes de validar cabeçalho e corpo; todo erro sai no envelope do C4, sem
  `SQLSTATE` nem PII; `Idempotency-Replayed: true` só aparece em replay. O transporte limita
  cabeçalho a 16 KiB e corpo a 2 MiB (`413 ADM_PAYLOAD_TOO_LARGE`), aplica prazo total de 5 s
  (`408 ADM_REQUEST_TIMEOUT` na leitura e `504 ADM_UPSTREAM_TIMEOUT` quando a ação estoura), com a
  escrita da resposta consumindo o restante do mesmo prazo (sem novo prazo de 5 s; se já venceu, só
  tenta a escrita imediata e fecha em timeout se bloquear); `Content-Length` não numérico ou repetido
  com valores diferentes e cabeçalho incompleto respondem `400 ADM_INVALID_HEADER`, corpo menor que
  o declarado responde `400 ADM_INVALID_BODY` e valor acima do teto (incluindo overflow) responde
  `413 ADM_PAYLOAD_TOO_LARGE` sem ler o corpo. O listener aceita até 32 conexões simultâneas; com o
  teto cheio, a conexão excedente espera na fila do sistema e só é aceita quando uma vaga é liberada,
  sem nova tarefa.
- **Depende de:** `dominio`, `aplicacao`, `bootstrap::banco`, `adaptadores::saida::wyd_server` e `infra`.
- **Testes:** unitários de transporte em `servidor/testes.rs` (14 testes: limites, `Content-Length`
  inválido/conflitante/overflow, cabeçalho e corpo truncados, prazos, respostas 400/408/413/504 e
  escrita dentro do prazo total) e `servidor/testes/conexoes.rs` (2 testes: teto de 32 conexões com a
  excedente aguardando vaga e conferência das constantes de prazos/limites; 16 no total), de
  rota/requisição/resposta, contrato em memória e os alvos PostgreSQL.
- **Risco de alteração:** alto — mudar rota, envelope ou cabeçalho quebra o BFF.

## `autenticacao`

- **Responsabilidade:** validar o token de serviço, comparar em tempo constante e resolver o papel
  mínimo; extrair `X-Trace-Id`.
- **API:** `ConfigAuth::{new, com_token, verificar, verificar_papel}`; `Papel` (`Admin > Moderator >
  Member`); `extrair_trace_id`.
- **Invariantes:** sem token ou token inválido é `401`; papel insuficiente é `403`; o papel e o staff
  nunca vêm do corpo; dois tokens são aceitos durante a rotação.
- **Depende de:** configuração de ambiente do composition root.
- **Testes:** token ausente/inválido, `member` em rota de `admin`, rotação com dois tokens e
  `X-Trace-Id` ausente.
- **Risco:** alto — é a barreira entre o portal e a escrita em `game`.

## `dominio`

- **Responsabilidade:** regras puras de papel, conta, moderação, carteira, canal, economia, controle,
  mercado, idempotência, conteúdo e sessão do portal.
- **API:** tipos e validações por agregado em `dominio/*`; `ErroDominio::status`/`codigo`.
- **Invariantes:** sem IO, sem `async`, sem `sqlx` e sem `std::env`; faixa, papel, motivo e estado são
  validados antes do SQL; o domínio não conhece HTTP nem banco.
- **Depende de:** nenhum módulo de infraestrutura.
- **Testes:** casos felizes, limites e recusas de cada validação.
- **Risco:** alto — é a regra de negócio compartilhada pelos casos de uso e testes de contrato.

## `aplicacao`

- **Responsabilidade:** orquestrar os casos de uso das ações e da leitura; concentrar o serviço de
  idempotência e as portas de banco, controle remoto e relógio.
- **API:** `caso_de_uso/*` (conta, moderação, carteira, canal, economia, controle, custódia, consulta,
  leitura), `servico/idempotencia.rs` e `porta/{acoes, leitura, controle_remoto, relogio}.rs`.
- **Invariantes:** nenhum caso de uso abre transação ou fala HTTP; a chave idempotente é única por
  `(chamador, método, rota-modelo, chave)`; registro concluído devolve o corpo gravado; corpo diferente
  é `409`; sem ack do controle não há escrita local.
- **Depende de:** `dominio` e as portas; os adaptadores são injetados pelo bootstrap.
- **Testes:** contrato em memória, dublês de portas e os cenários PostgreSQL.
- **Risco:** alto — sem isso, retry do portal duplica lançamento ou escrita.

## `bootstrap/banco`

- **Responsabilidade:** pool, preflight de papel, prazo de transação e tradução das portas para o
  envelope do contrato; o SQL, o pool e a unidade de trabalho pertencem ao `wyd-db`.
- **API:** `Banco::{conectar, com_pool, pool, verificar_papel, pronto, moderar, consultar_acao}`;
  reexports `Pedido*`/`Resultado*`; `PRAZO_TRANSACAO` de 2 s, `PRAZO_AQUISICAO` de 30 s,
  `PRAZO_CONTROLE_TOTAL` de 3,5 s (2 s de transação + 1,5 s de ack) e `MAX_CONEXOES` de 10.
- **Invariantes:** um pool por processo com 10 conexões; `READ COMMITTED`; `statement_timeout` de 2 s;
  `lock_timeout` de 1,5 s; deadline de 2 s no processo, inclusive em `pronto` e `consultar_acao`;
  `current_user = 'wyd_admin'`; toda escrita e `ops.audit_log` commitam juntos; nenhum `DELETE` fora
  da custódia; `src/` não referencia `sqlx::` diretamente.
- **Depende de:** `wyd-db` (série, papel, `GRANT` e portas SQL) e `dominio`/`aplicacao`.
- **Testes:** os alvos PostgreSQL, incluindo rollback, privilégio e reinício do processo.
- **Risco:** médio — pool ou transação mal dimensionados derrubam o portal por timeout.

## `server`

- **Responsabilidade:** cliente HTTP do canal de controle do `wyd-server` para kick e broadcast.
- **API:** `ConfigControle::{do_ambiente, de_texto, destino, destinos}`, `ClienteControle::{novo,
  indisponivel}` e a trait `CanalControle::{kick, broadcast}`; prazo de 1,5 s por destino e 3,5 s
  no total de kick/broadcast (2 s de transação + 1,5 s de ack).
- **Invariantes:** sem ack `200 {delivered_to}` não há escrita local; `broadcast` para todos soma os
  processos e falha se qualquer um não responder; token nunca é impresso; URL malformada ou material
  TLS ausente é fatal no boot; transporte mTLS TLS 1.3 obrigatório (`ADR-OPS-0022`).
- **Depende de:** contrato de `LAC-ADM-03` e do endpoint `POST /internal/v1/control` no `wyd-server`.
- **Testes:** servidor HTTP local com CA efêmera (`rcgen`), corpo, `Authorization`, soma de
  `delivered_to`, timeout e ausência de destino.
- **Risco:** alto — timeout ou handshake recusado vira `504`/`503` sem escrita.

## `infra`

- **Responsabilidade:** emitir uma linha JSON por ação, sem corpo, nota, mensagem, token ou PII, e
  fornecer o relógio do sistema para a porta de tempo.
- **API:** `Evento::da_resposta`, `Evento::para_linha` e `Evento::emitir`; relógio de produção.
- **Invariantes:** chaves fixas (`event`, `service`, `trace_id`, `action`, `route`, `outcome`, `status`,
  `audit_id`); `audit_id` é extraído da resposta, não do corpo da requisição; `/health` e `/ready` não
  geram evento.
- **Depende de:** nenhum módulo de negócio.
- **Testes:** serialização, replay, erro e resposta sem JSON.
- **Risco:** baixo — mas log com PII é incidente, não bug cosmético.

## `contrato`

- **Responsabilidade:** concentrar testes de contrato em memória (`tests/contrato/*`), cenários
  PostgreSQL (`tests/sistema/*`) e guardas de arquitetura e prazos (`tests/qualidade/guardas.rs`). Não é código de
  produção.
- **API:** nenhuma exportada em runtime.
- **Invariantes:** os testes usam os mesmos avaliadores e tipos do caminho HTTP, sem duplicar o
  contrato; não substituem os alvos PostgreSQL; a guarda reprova por nome `sqlx::` em `src/`, módulo
  acima de 300 linhas, IO em `dominio/` e literais SQL de prazo do caminho `pg` divergentes das
  constantes documentadas (`statement_timeout` 2 s e `lock_timeout` 1500 ms).
- **Depende de:** `http`, `dominio`, `aplicacao` e `bootstrap`.
- **Testes:** unitários da lib, contrato em memória, cenários PostgreSQL e guarda.
- **Risco:** baixo.

## Árvore de código e de teste

Medida: 127 arquivos `.rs` em `src/`, 13.756 linhas; 30 arquivos `.rs` em `tests/`, 6.988 linhas.
Os assuntos PostgreSQL moram num alvo só (`tests/sistema.rs` com `#[path] mod`).

```text
src/
├── main.rs              # composition root: desce para bootstrap::processo
├── lib.rs               # módulos públicos e documentação da fronteira
├── dominio/             # regras puras por agregado (conta, moderação, carteira, canal,
│                        # economia, controle, mercado, idempotência, conteúdo, portal, pessoa)
├── aplicacao/           # casos de uso, serviço de idempotência e portas
├── adaptadores/
│   ├── entrada/http/    # servidor (limites/prazos), requisição, resposta, autenticação,
│   │                    # rotas, despacho, saúde e handlers por assunto/portal
│   └── saida/wyd_server/ # cliente de controle mTLS e configuração
├── infra/               # log estruturado e relógio
└── bootstrap/           # configuração, composição, processo e banco (pool/portas do wyd-db)
tests/
├── contrato.rs + contrato/  # envelope, autenticação, idempotência, ações e leitura
├── sistema.rs + sistema/    # cenários PostgreSQL 17 (feature pg)
├── comum/                   # banco e TLS de teste
└── guardas.rs               # guarda de arquitetura e de prazos SQL (4 testes)
```
