---
name: revisar-codigo
description: Revisa código recém-escrito no WYD em uma passada só — corretude, linguagem, design, segurança, teste, performance, dependência e observabilidade — com achado por arquivo:linha e correção mínima. Use ao revisar diff de código, diagnosticar risco estrutural ou antes de abrir PR.
---

# Revisar código

Revisão é uma passada com eixos, não catorze skills carregadas "por garantia". O parecer tem severidade,
prova e correção mínima; o que não muda corretude, segurança ou contrato é sugestão, não bloqueio.

## Quando usar

- DDL nova ou alterada: carregue `revisar-schema` junto desta (donos do DDL não são documentação).

- Diff de código pronto para o PR, ou PR aberto antes do merge.
- Suspeita de risco estrutural, de segurança ou de regressão em código existente.
- Código gerado por agente que precisa de veredito antes de entrar na branch.

## Quando não usar

- Revisar página, contagem ou ADR: `revisar-documentacao` ou `auditar-planejamento`.
- Revisar workflow, Compose ou imagem: `revisar-infra`.
- Fechar a entrega inteira (escopo, DoD, issue, board): `revisar-entrega` decide e esta skill cobre o código.
- Formatação que `rustfmt`, o formatador do portal ou o formatador do projeto resolve.

## Pré-requisitos

- Escopo do diff conhecido: `git diff --stat` e a issue/página que ele atende.
- Norma dona aberta: `wyd-docs/docs/contribuir/praticas-de-engenharia.md`,
  `wyd-docs/docs/contribuir/padroes-de-engenharia.md` e a página de segurança do sistema.
- Compilador, lint e teste já rodados; sem isso a revisão começa pelo primeiro erro, não por opinião.

## Passos

1. **Delimite o diff.** Só o que mudou e o que ele toca diretamente. Achado fora do diff vira issue, não
   bloqueio do PR.
2. **Corretude e linguagem.** Leia o fluxo de erro e o caminho de entrada. Rust: `unwrap` novo, panic em
   biblioteca, SQL concatenado, async bloqueante. Python: tipagem ausente na fronteira, exceção ampla,
   `shell=True`, estado global. Next.js: dado no cliente, `any`, sessão só na UI.
3. **Design e acoplamento.** Fronteira respeitada, dependência apontando para dentro, padrão com problema
   nomeado. SOLID entra como pergunta: um motivo de mudança? contrato de trait preservado? interface
   mínima? Sem cenário de mudança, não é achado.
4. **Segurança.** Autorização no servidor, entrada validada, consulta parametrizada, segredo fora de log
   e DTO sem PII. O eixo tem critério e prova próprios na tabela abaixo — authz que depende de id do
   cliente é bloqueio, sempre.
5. **Teste.** Existe prova no nível certo? Falha sem a correção? Determinístico? Teste que só cobre o
   caminho feliz não prova a mudança.
6. **Performance.** Só com baseline e cenário. Alegação de ganho sem antes/depois no mesmo ambiente é
   hipótese; micro-otimização sem impacto medido é ruído.
7. **Dependência.** Versão, licença, duplicata e CVE com comando e data; patch separado de major.
8. **Observabilidade.** Erro que o operador precisa ver tem sinal? Log com PII ou segredo? `/health` e
   `/ready` continuam corretos?
9. **Classifique e limite.** P0 bloqueia merge (perda de dado, authz, segredo, panic em produção); P1
   corrige antes do merge; P2 vira issue; P3 é sugestão. No máximo dez achados por passada — o resto vira
   lista separada.
10. **Escreva o parecer no formato fixo.** `severidade | arquivo:linha | risco | correção mínima | prova`.
    Sem "código ruim"; diga o cenário que quebra.

### Eixo de segurança — prova por item

<!-- prova-por-item: qualidade-design -->
| Critério | Norma dona | Prova |
|---|---|---|
| identidade e autorização | `wyd-docs/docs/sistemas/wyd-db/arquitetura/seguranca.md` §Papéis do banco | `crates/wyd-db/tests/contrato/` |
| entrada não confiável | `wyd-docs/docs/sistemas/wyd-db/arquitetura/seguranca.md` §Ameaça considerada × controle | `cargo test --manifest-path crates/wyd-db/Cargo.toml` |
| segredo | `wyd-docs/docs/sistemas/wyd-db/arquitetura/seguranca.md` §O que nunca é gravado | `git grep -n "password" -- crates/` |
| criptografia | `wyd-docs/docs/sistemas/wyd-db/arquitetura/seguranca.md` §Política de credencial | `crates/wyd-db/src/identidade.rs` |
| aleatoriedade | `wyd-docs/docs/sistemas/wyd-db/arquitetura/seguranca.md` §Política de credencial | `cargo test --manifest-path crates/wyd-db/Cargo.toml` |
| comparação de segredo | `wyd-docs/docs/sistemas/wyd-db/arquitetura/seguranca.md` §Política de credencial | `cargo test --manifest-path crates/wyd-db/Cargo.toml` |
| TLS | `wyd-docs/docs/sistemas/wyd-db/arquitetura/seguranca.md` §Ameaça considerada × controle | `cargo tree --manifest-path crates/wyd-admin/Cargo.toml` |
| gestão de chave | `wyd-docs/docs/sistemas/wyd-db/arquitetura/seguranca.md` §O que nunca é gravado | `git grep -n "SIGNING_KEY" -- crates/` |

`sha2` no projeto é checksum de migration e de manifesto, não KDF de senha: hash de credencial segue
a tabela da página de segurança do banco, com custo decidido na instalação.

### Eixo de qualidade e design — prova por item

<!-- prova-por-item: performance-dependencias -->
| Critério | Norma dona | Prova |
|---|---|---|
| complexidade e ramos | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `make rust-test-unit` e `cargo clippy --manifest-path crates/wyd-db/Cargo.toml --all-targets` |
| duplicação | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `git diff --stat` |
| código morto | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `cargo build --manifest-path crates/wyd-db/Cargo.toml` |
| refatoração segura | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `make rust-test-unit` |
| SRP | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `git diff --stat` |
| OCP | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `git diff --stat` |
| LSP | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `cargo test --manifest-path crates/wyd-db/Cargo.toml` |
| ISP | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `cargo tree --manifest-path crates/wyd-core/Cargo.toml` |
| DIP | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `cargo tree --manifest-path crates/wyd-core/Cargo.toml` |
| fronteira e ciclo | `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` §2.3 | `cargo tree --manifest-path crates/wyd-core/Cargo.toml` |
| superfície pública | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `cargo doc --manifest-path crates/wyd-core/Cargo.toml` |
| anti-padrão | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `git grep -n "static mut" -- crates/` |

### Eixo de teste, performance, dependência e observabilidade — prova por item

<!-- prova-por-item: seguranca -->
| Critério | Norma dona | Prova |
|---|---|---|
| caso e nível | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §2 | `make rust-test-unit` |
| falha sem correção | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §8 | `make rust-test-unit` |
| determinismo | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §4 | duas execuções de `cargo test --workspace --exclude wyd-launcher-ui` |
| cobertura vs capacidade | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §6 | `make rust-cov` |
| baseline de performance | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §7 | `git diff --stat` e `LAC-SKILL-04` |
| ganho medido | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §7 | `git diff --stat` |
| versão e CVE | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §5.1 | `cargo audit` |
| duplicata de major | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §5.1 | `cargo tree --duplicates` |
| licença | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §5.1 | `cargo deny check licenses` |
| upgrade separado | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §5.1 | `git log --oneline develop..HEAD` |
| sinal operacional | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §7 | `git grep -n "tracing" -- crates/` |
| PII no sinal | `wyd-docs/docs/sistemas/wyd-db/arquitetura/seguranca.md` §O que nunca é gravado | `git grep -n "tracing::" -- crates/` |

## Ferramentas

| Ferramenta | Uso | Limite |
|---|---|---|
| `git diff` / `gh pr diff` | delimitar o que revisar | revisão não é leitura do repositório inteiro |
| `cargo clippy`, `npm run lint`/`typecheck`/build | primeiro erro real | lint verde não é corretude |
| `cargo audit`, `cargo deny` | CVE, licença e duplicata | comando e data no parecer |
| `cargo tree` | fronteira e dependência | leitura |
| `freebuff-sequential-thinking` | diff grande com muitos eixos | achados vão para o PR |

Contrato completo em `usar-ferramentas`.

## Como verificar

| Alegação | Prova |
|---|---|
| compila e passa lint | comando e saída no parecer |
| achado é real | cenário que quebra ou teste que falha |
| correção preserva contrato | teste existente ou novo citado |
| segurança fechada | authz no servidor e consulta parametrizada no diff |
| sem segredo | busca no diff e no log de erro |
| ganho medido | antes/depois no mesmo cenário |

## Quando parar e perguntar

- A correção exige mudar contrato público, schema, fronteira ou dependência.
- O veredito depende de decisão de arquitetura ainda aberta.
- O risco é de segurança e a correção muda comportamento observável.
- O baseline não existe e o pedido é aprovar ganho de performance.

## Armadilhas

- **Reescrever por gosto** e chamar de revisão.
- **Carregar todos os eixos em toda revisão**: tempo gasto sem achado.
- **Achado sem arquivo:linha** e sem cenário.
- **Segurança só na UI**, `SELECT *`, id do cliente como autorização.
- **"Depois a gente otimiza"** sem medição.
- **Aprovar com P0 aberto** porque o resto está bonito.
