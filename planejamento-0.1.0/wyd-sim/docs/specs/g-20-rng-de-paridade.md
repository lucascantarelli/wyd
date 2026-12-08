# G-20 — RNG de paridade (`rand()` do MSVC)

> Pergunta: "como o sorteio do servidor bate byte a byte com o do cliente 7662?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-sim` (módulo) + `wyd-core` (consumo)
> Base: `planejamento-0.1.0/wyd-sim/lacunas.md` (`LSIM-07`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LSIM-07`); sem código. É a
exceção registrada a `LCORE-03`: o `wyd-sim` continua função pura fora do RNG, e o RNG é o único
módulo de sorteio autorizado.

## 1. Escopo decidido

Reimplementar byte a byte o `rand()` do MSVC; preservar a ordem das chamadas por fórmula; o módulo
vive no `wyd-sim`, com exceção registrada a `LCORE-03`; vetor de seeds com a saída do legado; o core
consome o sorteio por interface tipada.

## 2. Requisitos

### RF-RNG-001 — Sequência idêntica ao legado
- **Entrada:** seed.
- **Saída:** sequência de números.
- **Aceitação:** para a mesma seed, a sequência é idêntica byte a byte à do `rand()` do MSVC usada
  pelo cliente 7662.

### RF-RNG-002 — Ordem de chamadas
- **Entrada:** fórmula que consome sorteio.
- **Saída:** resultado reproduzível.
- **Aceitação:** a ordem das chamadas é fixada pela fórmula e documentada; mudar a ordem muda o
  vetor e exige nova versão.

### RF-RNG-003 — Localização e fronteira
- **Entrada:** consumo pelo core.
- **Saída:** valor sorteado por interface tipada.
- **Aceitação:** o módulo mora no `wyd-sim`; nenhum outro módulo chama RNG de plataforma; o core não
  recebe o estado interno do gerador.

### RF-RNG-004 — Vetor de seeds
- **Entrada:** pelo menos uma seed documentada.
- **Saída:** vetor de saída do legado.
- **Aceitação:** o vetor é arquivo de teste; a implementação que divergir em um valor falha; o vetor
  é a prova de paridade.

### RNF-RNG-001 — Sem RNG de plataforma
- **Critério:** proibido `rand`, `thread_rng` ou equivalente no caminho de cálculo; o sorteio vem do
  módulo de paridade.

## 3. Dados

Nenhuma tabela. O vetor de seeds é fixture de teste, com a saída do legado registrada.

## 4. Fio e payloads

O RNG não atravessa o fio: ele produz o resultado que o servidor envia. Nenhum opcode depende dele.

## 5. Pendente do legado (`H`)

- Captura da saída do `rand()` do cliente 7662 para as seeds escolhidas.
- Fórmulas que hoje consomem sorteio sem ordem declarada devem declarar a ordem antes da paridade.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-sim/lacunas.md` (`LSIM-07`) e
  em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: teste com vetor de seed e teste de que nenhum outro caminho sorteia.
