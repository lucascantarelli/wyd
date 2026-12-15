# G-19 — Aceite de termos, atalho e bloqueio com cliente aberto

> Pergunta: "quais comportamentos do launcher original entram e quais ficam de fora?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-launcher`
> Base: `planejamento-0.1.0/wyd-launcher/lacunas.md` (`LLCH-06`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LLCH-06`); sem código. O
texto do termo é o que o portal versiona e publica, decidido em 2026-12-14.

## 1. Escopo decidido

O aceite de termos entra na `0.1.0`, com o texto do portal; o bloqueio com o cliente já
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

### Termo do launcher — o texto do portal

O termo do launcher é o texto que o portal versiona. O launcher não escreve cláusula e não embute
string (RNF-LCH-001); ele lê o texto e a versão publicados.

**Onde o texto mora.** O dono é o portal. O texto é recurso versionado do repositório do portal: um
arquivo por documento e por versão, em `public/`, a única pasta que o Next.js publica sem rota.

| Documento | Arquivo | URL pública |
|---|---|---|
| Termo de uso | `wyd-portal/public/termos/<versao>/termos.md` | `/termos/<versao>/termos.md` |
| Política de privacidade | `wyd-portal/public/termos/<versao>/privacidade.md` | `/termos/<versao>/privacidade.md` |

`<versao>` é o valor de `TERMS_VERSION`, no formato do default atual (`2026-12-03`). A URL não pede
sessão. Não há tabela, CMS nem string embutida.

**Versão corrente publicada.** O portal publica `/termos/atual.json` com `version`, `terms` e
`privacy`. Esse arquivo é gerado de `termsVersion()`, nunca escrito à mão, para a versão ter uma fonte
só. Quem precisa da versão antes do texto (o launcher) lê esse endereço; o texto vem dos dois arquivos
da tabela acima.

**O que existe hoje (medido em 2026-12-14).** Nenhum dos três arquivos existe, e o portal não serve
página nem rota de termo. O que existe é a versão, não o texto: `termsVersion()` em
`wyd-portal/src/infra/env.ts` lê `TERMS_VERSION` e cai em `2026-12-03` sem a variável; o serviço
`portal` do `docker-compose.yml` fixa o mesmo default, e o modelo está no `.env.example`. O cadastro
grava a versão em `portal.person_consent.version` (`registerPerson`, em `wyd-portal/src/auth/auth.ts`),
e `/conta/consentimentos` oferece novo aceite da mesma versão. O consentimento fica em
`portal.person_consent`, com as linhas `terms` e `privacy` na versão `2026-12-03` (`GAP_INVENTORY`,
verificação de 2026-12-13, dados de domínio dos seeds); a página de consentimentos é
`/conta/consentimentos` (`wyd-docs/docs/sistemas/wyd-portal/arquitetura/rotas-e-permissoes.md`). Publicar o texto é
trabalho de implementação, não decisão desta página.

**Como a versão sobe.** Um único commit (1) cria `public/termos/<versao-nova>/` com os dois
documentos e (2) muda `TERMS_VERSION` para `<versao-nova>` no `.env.example` e no default do Compose.
O nome da pasta é a versão: pasta e variável têm de casar. Arquivo de versão já publicada não se
edita; correção de texto é versão nova, com pasta nova. As pastas antigas ficam, porque
`portal.person_consent` guarda a versão que cada pessoa aceitou e essa linha tem de continuar
explicável. Se a pasta da versão corrente faltar, o portal falha de forma visível; ele não cai para a
versão anterior.

**Leitura pelo launcher.** O launcher compara a versão que gravou com `version` de
`/termos/atual.json` e mostra o texto dos caminhos publicados. Enquanto os arquivos não existirem, o
aceite do launcher não tem texto para mostrar; o launcher não cria texto nem cláusula.

**Como a versão aceita é gravada.** O aceite e a versão do texto aceito são gravados localmente, no
launcher (RF-LCH-001 e RNF-LCH-001), porque o servidor não participa do aceite nesta entrega (§4). O
formato do arquivo local fica para a implementação; o contrato exige só que a versão esteja gravada
junto do aceite.

**Quando a versão do portal muda.** O aceite anterior deixa de valer e o launcher pede novo aceite
antes de jogar (RF-LCH-001). Para isso, ele compara a versão gravada com `version` de
`/termos/atual.json`. A decisão de 2026-12-14 não cria cláusula nova: só fixa que o texto e a versão
são os do portal.

## 3. Dados

O aceite é estado local do launcher, com versão do texto. Nenhuma tabela nova e nenhum dado do jogo.

## 4. Fio e payloads

Não há fio: a decisão é local ao launcher. O servidor não participa do aceite nesta entrega.

## 5. Decidido pelo dono (2026-12-14)

- **Texto e versão do termo:** o launcher reusa o texto e a versão que o portal publica; a versão
  aceita é gravada localmente. Não nasce texto novo.
- **Rótulo do atalho:** o nome do produto, sem campo novo. O ícone é o do produto.
- **Caminho do texto e subida de versão (fechado nesta página em 2026-12-14, a pedido do dono):**
  o texto é arquivo versionado em `wyd-portal/public/termos/<versao>/`; a versão sobe no commit que
  cria a pasta e muda `TERMS_VERSION`; a versão corrente sai em `/termos/atual.json`.

O texto do termo continua sendo recurso versionado do portal (`TERMS_VERSION`); o launcher não
embute string. O dono, o caminho do arquivo, o registro da versão e a troca de versão estão na §2,
seção "Termo do launcher".

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-launcher/lacunas.md`
  (`LLCH-06`) e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Versão e registro do termo em `portal.person_consent`: `GAP_INVENTORY.md`, verificação de
  2026-12-13 (dados de domínio dos seeds); página `/conta/consentimentos` em
  `wyd-docs/docs/sistemas/wyd-portal/arquitetura/rotas-e-permissoes.md`.
- Caminho e versão do texto medidos em 2026-12-14: `termsVersion()` em `wyd-portal/src/infra/env.ts`;
  default `2026-12-03` no `.env.example` e no serviço `portal` do `docker-compose.yml`; escrita da
  versão em `portal.person_consent.version` por `registerPerson` (`wyd-portal/src/auth/auth.ts`).
  Os arquivos de texto e `/termos/atual.json` ainda não existem.
- Prova futura: teste de aceite exigido, de nova versão do termo e de atalho idempotente.
