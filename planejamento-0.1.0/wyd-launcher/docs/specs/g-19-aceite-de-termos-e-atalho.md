# G-19 — Aceite de termos, atalho e bloqueio com cliente aberto

> Pergunta: "quais comportamentos do launcher original entram e quais ficam de fora?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-launcher`
> Base: `planejamento-0.1.0/wyd-launcher/lacunas.md` (`LLCH-06`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LLCH-06`); sem código. O
texto do termo é fornecido pelo dono antes da implementação.

## 1. Escopo decidido

O aceite de termos entra na `0.1.0`, com texto fornecido pelo dono; o bloqueio com o cliente já
aberto **não** entra — múltiplas instâncias são permitidas; o atalho na área de trabalho entra.

## 2. Requisitos

### RF-LCH-001 — Aceite de termos
- **Entrada:** primeira execução e texto do termo.
- **Saída:** aceite registrado ou launcher bloqueado até o aceite.
- **Aceitação:** o aceite é exigido antes de jogar; o registro do aceite é local e versionado com o
  texto aceito; mudar o texto exige novo aceite.

### RF-LCH-002 — Atalho na área de trabalho
- **Entrada:** opção do launcher.
- **Saída:** atalho criado.
- **Aceitação:** o atalho aponta para o executável atual; criar duas vezes não duplica o atalho;
  remover o atalho não afeta a instalação.

### RF-LCH-003 — Múltiplas instâncias
- **Entrada:** abertura com o cliente já aberto.
- **Saída:** nova instância permitida.
- **Aceitação:** o launcher não bloqueia por instância existente; o comportamento anterior de
  bloqueio é removido, não apenas desligado por flag.

### RNF-LCH-001 — Texto do termo fora do código
- **Critério:** o texto do termo é recurso versionado, não string embutida; a versão aceita é
  registrada junto do aceite.

## 3. Dados

O aceite é estado local do launcher, com versão do texto. Nenhuma tabela nova e nenhum dado do jogo.

## 4. Fio e payloads

Não há fio: a decisão é local ao launcher. O servidor não participa do aceite nesta entrega.

## 5. Pendente do dono (`H`)

- Texto e versão do termo de uso.
- Rótulo e ícone do atalho, se o dono quiser um diferente do nome do produto.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-launcher/lacunas.md`
  (`LLCH-06`) e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: teste de aceite exigido, de nova versão do termo e de atalho idempotente.
