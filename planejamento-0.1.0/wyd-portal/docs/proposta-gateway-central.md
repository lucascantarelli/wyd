> Pergunta: "vale tirar o SQL direto do `wyd-portal` e concentrar toda a comunicação em um gateway?"
> Público: arquitetura e equipes do `wyd-portal`, `wyd-admin` e `wyd-server`
> Dono: arquitetura
> Base: `arquitetura/fronteira.md` §3/§7; `wyd-admin/docs/arquitetura/fronteira.md` §1/§4; `AGENTS.md` §5, itens 8 e 10
> Revisado em: 2026-12-11

**Estado:** proposto (2026-12-11) — decisão aprovada pelo dono em 2026-12-11 (opção B, em fases, com a
sessão no gateway); implementação não começou. Nenhuma linha de `wyd-portal/` ou `crates/wyd-admin/`
mudou por causa desta página.

**Níveis:** `V` — medido nesta árvore, com o comando ao lado; `P` — planejado, não existe. A página não
usa `H`: o que não foi medido aparece como `P`, não como hipótese.

## 1. O pedido e o que existe hoje

O pedido do dono em 2026-12-11: adotar um gateway como caminho único de comunicação e retirar do
`wyd-portal` o acesso direto ao banco.

O navegador nunca fala com o PostgreSQL: quem fala é o servidor do portal. A fronteira
"navegador ↔ banco" já está fechada; o que esta página discute é "servidor do portal ↔ banco".

| Caminho | Quem executa | Medição (`V`, 2026-12-11) |
|---|---|---|
| leitura de `portal`, `content` e `ops` | BFF do portal | `grep -rl 'from "@/banco/db"' wyd-portal/src` = 14 arquivos; `59` leituras de `portal`, `13` de `content` e `4` de `ops` (`FROM`/`JOIN`) |
| escrita em `portal` e `ops` | BFF do portal | 50 comandos: `30 UPDATE portal.`, `18 INSERT INTO portal.` e `2 INSERT INTO ops.` |
| leitura de estado de jogo | BFF, pelas views de `portal` | `SELECT … FROM portal.v_*`; `wyd_portal` não tem `USAGE` em `game` (`0001_bootstrap.sql` §13–§15) |
| escrita em `game` e ação de staff | `wyd-admin`, por HTTP | `wyd-portal/src/adaptadores/saida/admin/cliente.ts`; `POST /accounts`, `PUT /channels/{grupo}/{canal}` |
| comando no processo de jogo | `wyd-server`, por HTTP | `POST /internal/v1/control` (`crates/wyd-server/src/adaptador/entrada/http/controle.rs`) |
| entrega de item e ouro | fila `ops.delivery_queue` | worker em `crates/wyd-server/src/adaptador/saida/postgres/entrega.rs` |

Volume do que seria movido: `grep -rn '\.query' wyd-portal/src --include='*.ts' | wc -l` = 128 chamadas
em 16 arquivos, sobre 23 rotas de API e 19 páginas. Dois E2E (`tests/e2e/planejamento.mjs` e
`tests/e2e/fronteira-papel.mjs`) abrem conexão própria no PostgreSQL e teriam de mudar de forma.

## 2. Prática usual, dita sem enfeite

Gateway concentra contrato, credencial, autorização e auditoria em um ponto. Ele resolve problema real
quando quem chama não é confiável ou quando a credencial de banco circula em muitos processos.

Aqui, quem chama o banco é o próprio servidor Next.js. Então o ganho **não** é esconder o banco do
navegador — isso já acontece —, e sim:

- uma credencial de banco a menos no parque de processos;
- um contrato só para leitura e escrita, com erro tipado;
- um log e uma auditoria no ponto de entrada;
- o portal livre de `GRANT` e de conhecimento de tabela.

O custo correspondente:

| Custo | Efeito | Estado |
|---|---|---|
| salto HTTP por consulta | leitura de página deixa de ser uma query local | `P`; latência não medida |
| serviço no caminho crítico | gateway fora = site fora, inclusive home e login | `P` |
| contrato maior | 128 chamadas viram rotas tipadas com DTO e erro | `P` |
| transação deslocada | 50 escritas passam a transacionar no gateway, com idempotência nas ações de mercado | `P` |
| sessão | `getSession()` faz query hoje; passa a ser chamada HTTP por requisição | `P` |
| E2E e CI | os dois E2E trocam de DSN para URL de serviço | `P` |

## 3. As três opções

| # | Opção | O que muda | Custo | Risco |
|---|---|---|---|---|
| A | crate novo `wyd-gateway` | terceiro processo, único com SQL do portal; `wyd-admin` fica atrás dele ou é absorvido | alto: serviço, deploy, token e contrato novos | gateway + admin no caminho de cada ação |
| B | `wyd-admin` vira o gateway | amplia o contrato C4 com rotas de leitura e escrita de `portal`/`ops`/`content` e muda o nome do sistema | médio: reusa token, idempotência, auditoria e deploy existentes | serviço cresce de 14 rotas para o conjunto inteiro |
| C | manter BFF com SQL | nada | zero | dois caminhos de acesso ao banco, que é o que o pedido quer fechar |

**Recomendação: B, em fatias.** O `wyd-admin` já é o único executor de escrita em `game`, já tem
`Idempotency-Key`, prazo, erro tipado e auditoria na mesma transação (`ADR-ADM-0001`). A opção A cria um
serviço a mais para depois mover o mesmo código; a C mantém a fronteira atual.

## 4. Fatias da opção B (`P`)

| Fatia | Entrega | Prova |
|---|---|---|
| G1 | contrato de leitura para `content` e views de `portal` | teste de contrato do gateway; portal público sem `db()` |
| G2 | contrato de leitura e escrita de `portal` (conta, CMS, configuração) | E2E de conta e CMS pela URL do gateway |
| G3 | sessão e autenticação | `getSession()` sem query local; teste de sessão revogada |
| G4 | mercado: anúncio, lance, carteira, disputa e fechamento | fechamento com `SKIP LOCKED` no gateway, idempotente |
| G5 | retirada da credencial | `grep -rn 'from "@/banco/db"' wyd-portal/src` = 0 e `DATABASE_URL` fora de `wyd-portal/` |

Cada fatia termina com o portal funcionando; nenhuma exige big bang.

## 5. O que fecha a fronteira

```bash
grep -rn 'from "@/banco/db"' wyd-portal/src | wc -l      # esperado: 0
grep -rn 'DATABASE_URL' wyd-portal --include='*.ts' | wc -l  # esperado: 0
```

Enquanto os dois números não forem zero, a decisão não está em vigor. O `GRANT` de `wyd_portal` em
`portal`, `content` e `ops` só pode ser retirado depois da G5.

## 6. Decisões que esta página não toma

| Assunto | Quem decide |
|---|---|
| Nome, fronteira e pasta do serviço (crate novo ou renomear o `wyd-admin`) | dono, com arquitetura; sistema novo passa por `LPDOC-08` e `AGENTS.md` §6 |
| Forma das rotas, payload, códigos e prazos | contrato C4 ampliado, depois em ADR |
| Dono da escrita de `portal` quando ela sair do BFF | arquitetura; hoje é o BFF por `LAC-POR-01` |
| Meta de latência e capacidade do gateway | `wyd-ops`, medido antes de aceitar |
| Se a sessão continua JWT local ou vira consulta ao gateway | arquitetura + segurança |

## 7. Decisão registrada (2026-12-11)

O dono respondeu **B**, **em fases começando pela leitura** (G1 → G5) e **com a sessão no gateway**:
nenhuma consulta SQL fica no portal, nem `portal.person_session`.

O que a decisão muda, e onde:

| Documento | Estado hoje | Muda em |
|---|---|---|
| `docs/arquitetura/fronteira.md` §3/§7 | escrita em `portal` é do BFF (`LAC-POR-01`); portal lê por SQL | G2 e G5 — a escrita de `portal` passa a ser do gateway e o portal fica sem `USAGE` |
| `docs/arquitetura/consumo-do-banco.md` | tabela tela → tabela lida por SQL | G1 e G2 — passa a nomear rota do gateway |
| `wyd-admin/docs/arquitetura/contrato-c4.md` | 14 rotas, só de ação | página nova de contrato de leitura (G1), antes de qualquer código |
| `.env.example` e `README.md` | chamam o `wyd-admin` de gateway, sem serviço no Compose | G5 — variáveis de topologia batem com o processo real |

## 8. Próximo passo

1. ADR da fronteira, com a issue que o põe em vigor (`AGENTS.md` §5, item 3); a issue só nasce com
   pedido explícito do dono.
2. Página do contrato de leitura da G1, com rota, DTO, erro e prazo por recurso.
3. G1 em código, com teste de contrato no gateway e o portal público sem `db()`.

Nenhuma linha de código nasce antes dos passos 1 e 2 (`AGENTS.md` §5, itens 1 e 8).
