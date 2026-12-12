> Pergunta: "quais unidades de código o `wyd-admin` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-admin`
> Dono: equipe do wyd-admin
> Base: [contrato C4](contrato-c4.md); `ações` (`planejamento-0.1.0/wyd-admin/docs/specs/acoes.md`); `crates/wyd-admin/` (medido em 2026-12-01)
> Revisado em: 2026-12-01

**Estado:** proposto (2026-11-21; árvore real medida em 2026-12-01). O crate tem 33 arquivos `.rs`,
testes de lib e seis alvos PostgreSQL; as 11 rotas de ação e as três utilitárias são atendidas.

## `http`

- **Responsabilidade:** ler a requisição HTTP/1.1, autenticar, validar cabeçalho e corpo, chamar a ação
  e serializar [`Resposta`] com status, corpo JSON e cabeçalhos.
- **API:** `Resposta::{nova, com_cabecalho, repetida, para_wire}`; `avaliar*` para os testes de contrato;
  `avaliar_com_banco` e `avaliar_com_banco_e_controle` para o caminho de produção; `servir_com_banco_e_controle`
  para o listener. Os submódulos `canal`, `controle`, `economia` e `mercado` cuidam das rotas da sua
  responsabilidade, sem um roteador de framework.
- **Invariantes:** `/health` não toca no banco; `/ready` faz `SELECT` real; rota de mutação não abre
  transação antes de validar cabeçalho e corpo; todo erro sai no envelope do C4, sem `SQLSTATE` nem PII;
  `Idempotency-Replayed: true` só aparece em replay.
- **Depende de:** `auth`, `acoes`, `banco`, `idempotencia` e `server`.
- **Testes:** unitários de `http`, contrato em memória e os seis alvos PostgreSQL.
- **Risco de alteração:** alto — mudar rota, envelope ou cabeçalho quebra o BFF.

## `auth`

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

## `idempotencia`

- **Responsabilidade:** validar a chave, canonicalizar o JSON, calcular SHA-256 e manter o registro de
  referência em memória para os testes de contrato.
- **API:** `chave_valida`, `ContextoIdempotencia::novo`, `RegistroIdempotencia::{begin, complete, fail,
  consultar}`, `hash_canonico`/`sha256_hex` e `mapear_erro`.
- **Invariantes:** a chave é única por `(chamador, método, rota-modelo, chave)`; corpo diferente é
  `409`; `completed` devolve o corpo gravado; `failed` pode ser retomado; o registro de produção é o
  SQL de `banco`, não o mapa em memória.
- **Depende de:** nenhum módulo de negócio; o adapter SQL usa o contexto e o hash puros.
- **Testes:** repetição, corpo divergente, consulta por chave, chave malformada e concorrência no alvo
  PostgreSQL.
- **Risco:** alto — sem isso, retry do portal duplica lançamento.

## `acoes`

- **Responsabilidade:** validar o domínio de cada ação e manter os dublês de referência usados pelos
  testes de contrato.
- **API:** um módulo por ação — `moderacao`, `carteira`, `canal`, `economia`, `controle` e `mercado` —,
  cada um com seu corpo, erro tipado e funções puras de validação.
- **Invariantes:** nenhum campo `expected_*` é ignorado; faixa, papel, motivo e estado são validados
  antes do SQL; a custódia move o item em uma única transação; a ação não escreve em `portal`.
- **Depende de:** `banco` para persistir e `server` para kick/broadcast.
- **Testes:** casos felizes, entrada inválida, alvo ausente, replay, concorrência e efeitos no banco.
- **Risco:** alto — é onde a regra de escrita vive.

## `banco`

- **Responsabilidade:** pool, preflight de papel, transação padrão e repositórios SQL de cada ação.
- **API:** `Banco::{conectar, com_pool, pool, verificar_papel, pronto, moderar, consultar_acao}`; `pool()` retorna `&wyd_db::Pool` (opaco); o acesso ao `sqlx::PgPool` subjacente é via `.inner()` (apenas testes e portas do `wyd-db`).
  `abrir_transacao_padrao` (privado do módulo); pedidos e resultados por ação em `banco::{canal,
  carteira, controle, economia, mercado}`.
- **Invariantes:** um pool por processo com 10 conexões; `READ COMMITTED`; `statement_timeout` de 2 s;
  `lock_timeout` de 1,5 s; deadline de 2 s no processo; `current_user = 'wyd_admin'`; toda escrita e
  `ops.audit_log` commitam juntos; nenhum `DELETE` fora da custódia.
- **Depende de:** `wyd-db` (série, papel e `GRANT`) e `acoes` (corpo já validado).
- **Testes:** os seis alvos PostgreSQL, incluindo rollback, privilégio e reinício do processo.
- **Risco:** médio — pool ou transação mal dimensionados derrubam o portal por timeout.

## `server`

- **Responsabilidade:** cliente HTTP do canal de controle do `wyd-server` para kick e broadcast.
- **API:** `ConfigControle::{do_ambiente, de_texto, destino, destinos}`, `ClienteControle::{novo,
  indisponivel}` e a trait `CanalControle::{kick, broadcast}`; prazo de 1,5 s.
- **Invariantes:** sem ack `200 {delivered_to}` não há escrita local; `broadcast` para todos soma os
  processos e falha se qualquer um não responder; token nunca é impresso; URL malformada é fatal no
  boot.
- **Depende de:** contrato de `LAC-ADM-03`; o endpoint real é obrigação do plano do `wyd-server`.
- **Testes:** servidor HTTP local, corpo e `Authorization`, soma de `delivered_to`, timeout e ausência
  de destino.
- **Risco:** alto — o processo do jogo ainda não oferece o endpoint; o cliente é provado com dublê.

## `observabilidade`

- **Responsabilidade:** emitir uma linha JSON por ação, sem corpo, nota, mensagem, token ou PII.
- **API:** `Evento::da_resposta`, `Evento::para_linha` e `Evento::emitir`; `Resultado` distingue
  `success`, `replay` e `error`.
- **Invariantes:** chaves fixas (`event`, `service`, `trace_id`, `action`, `route`, `outcome`, `status`,
  `audit_id`); `audit_id` é extraído da resposta, não do corpo da requisição; `/health` e `/ready` não
  geram evento.
- **Depende de:** nenhum módulo de negócio.
- **Testes:** serialização, replay, erro e resposta sem JSON.
- **Risco:** baixo — mas log com PII é incidente, não bug cosmético.

## `contrato`

- **Responsabilidade:** concentrar testes de contrato em memória por área (`auth`, `idempotencia`,
  `moderacao`, `saude`). Não é código de produção.
- **API:** nenhuma exportada em runtime; os módulos existem sob `#[cfg(test)]`.
- **Invariantes:** os testes usam os mesmos avaliadores e tipos do caminho HTTP, sem duplicar o
  contrato; não substituem os alvos PostgreSQL.
- **Depende de:** `http`, `auth`, `idempotencia` e `acoes`.
- **Testes:** unitários da lib e os inline dos demais módulos; a contagem mora em `ajustes-devops.md` §5.6.
- **Risco:** baixo.

## Árvore de código e de teste

Medida em 2026-12-01: 33 arquivos `.rs` em `src/`, 8.776 linhas; seis arquivos em `tests/`, 4.314
linhas; cenários PostgreSQL.

```text
src/
├── main.rs              # composition root: DSN, pool, controle, listener
├── lib.rs               # módulos públicos e documentação da fronteira
├── http/                # requisição, respostas e rotas; submodulos por ação
├── auth/                # token de serviço, papel e trace_id
├── idempotencia/        # chave, hash canônico e registro de referência
├── acoes/               # validação e dublês por ação
├── banco/               # pool, transação e SQL por ação
├── server/              # cliente do canal de controle do wyd-server
├── observabilidade.rs   # evento JSON por ação
└── contrato/            # testes de contrato em memória (cfg(test))
tests/
├── integracao_pg.rs     # conta/carteira, idempotência e auditoria (23)
├── custodia.rs          # mercado e item em um lugar só (11)
├── canais.rs            # configuração de canal (10)
├── economia.rs          # imposto e preço (16)
├── kick_broadcast.rs    # controle e ack (12)
└── auditoria.rs         # audit_id e replay (4)
```

Os alvos `contrato.rs`, `acoes.rs`, `idempotencia.rs` e `papel.rs` que o plano original previa não
existem como arquivos separados: a cobertura equivalente está nos módulos `src/contrato/*` e nos seis
alvos acima. Criar arquivo novo só se uma capacidade deixar de ser provada por esses alvos.
