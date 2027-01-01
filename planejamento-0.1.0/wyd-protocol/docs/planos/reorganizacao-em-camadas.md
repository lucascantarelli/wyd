# Plano do `wyd-protocol`: camadas, testes e contratos de fio

> Pergunta: "como o `wyd-protocol` separa modelo de fio, codec, validação e tabelas geradas sem misturar contrato com transporte, e como prova cada pacote contra fixtures e capturas?"
> Público: desenvolvimento, arquitetura e QA do `wyd-protocol`
> Dono: equipe do `wyd-protocol`
> Base: [plano de testes](plano-de-testes.md); [métricas](metricas.md); [manual de domínio](../../../wyd/README.md); [classes](../../../wyd/classes.md); [reorganização do `wyd-db`](../../../wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md); [reorganização do `wyd-admin`](../../../wyd-admin/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-portal`](../../../wyd-portal/docs/planos/reorganizacao-em-camadas.md)
> Revisado em: 2026-12-18

**Estado:** aceito (2026-12-15); **plano concluído em 2026-12-17**, com o complemento `LPRT-16` entregue em 2026-12-17. As fases `P0`, `P1` e `P2` foram executadas em 2026-12-15 e as fases `P3`, `P4` e `P5` em 2026-12-17: a `P5` rodou o roundtrip dos 28 payloads, adicionou propriedade/fuzz de tamanho e as guardas de IO e de 300 linhas; o gerador versionado (`LPRT-16`) ganhou comando Rust, entrada em `entrada/7662/` e teste de diff. As capturas reais de 2026-12-20/21 foram executadas, mas a prova de bytes em golden segue pendente de segunda leitura independente e anonimização (`LPRT-03`/`LPRT-06`), sem nova decisão de dono; a `P3` preservou as fixtures sintéticas como caso `H` e a `P4`/`P5` mantiveram o caso `H` sem inventar handshake; a paridade real com cliente em golden continua condicionada à aceitação da captura A1 (executada em 2026-12-21; segunda leitura e anonimização pendentes). O último pendente do mapa de migração (`error.rs` → `erro.rs`) foi fechado em 2026-12-18: o módulo virou `src/erro.rs`, `lib.rs` reexporta `erro::{ErrorClass, ProtocolError}` e a guarda de contrato `modulo_de_erro_usa_nome_em_portugues` reprova a volta de `error.rs`; o plano não tem mais item pendente de camadas.

**Início do planejamento (2026-12-14).** As 17 perguntas de aceite foram respondidas
([`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.2). O plano foi aceito em
2026-12-15; a fase `P0` foi executada no mesmo dia, sem inventar handshake.

A marcação foi por sistema (opção A da §9.1 do checklist): a linha deste sistema está marcada como aceita desde 2026-12-15.

| Decisão | Como fica neste plano |
|---|---|
| `Q2` camadas | confirmadas como escritas na §3 e na §4 |
| `Q3` fases | `P0`–`P5` e o critério de saída da §5 valem |
| `Q4` matriz | matriz reduzida: a prova é esta página, com a revisão §2 |
| `Q7` cobertura | entrada nova na matriz, com `--ignore-filename-regex 'gerado'` (caminho isolado na `P4`) e piso de 85% na fase `P0` |
| `Q11` teto | 300 linhas com guarda; nenhum arquivo manual acima do teto após a `P2` e a `P3`; a `P5` cria a guarda que reprova por nome em `src/` com `src/gerado/` dispensado; a tabela gerada em `gerado/opcodes.rs` é a exceção declarada |
| `Q13` GAP | citação por seção e item, lida em 2026-12-14 |
| `Q17` verificação | aceite documental; a validação de documento é `make doc-build` (Zensical `--strict`) na fase `P0` e no primeiro PR |
| `LPRT-03`/`LPRT-06` captura | decidido em 2026-12-14 (reposto): `LPRT-03` assume pronto e segue; `LPRT-06` espera a captura antes de implementar encoding. A captura é a opção A da §9.1 do checklist: o dono opera `ECAP` e o peer A1 com o cliente 7662 e registra data, operador e janela; a prova de byte entra com essa captura |

**Estado do planejamento (`V`, 2026-12-14)**

| Estado | O que |
|---|---|
| Decidido | as 17 perguntas de aceite, as fases `P0`–`P5`, o teto de 300 linhas com a tabela gerada dispensada e `LPRT-03` = assumir e seguir; `LPRT-06` = esperar a captura. A captura é a opção A da §9.1 do checklist, com o dono operando `ECAP` e o peer A1; `P3`, `P4` e `P5` executadas em 2026-12-17 sem inventar handshake; o plano `P0`–`P5` está concluído |
| Em aberto | nenhuma decisão de dono; a captura do cliente 7662 é a opção A da §9.1 do checklist, com operador e janela do dono; a prova de bytes em golden segue `H` |
| Depende de | `wyd-client` para a captura; `wyd-server` para a prova de bytes no binário (§2.2) |

**Níveis de afirmação nesta página**

| Nível | Cobre, nesta página | Fonte |
|---|---|---|
| `P` | árvore-alvo, fases, critérios de saída | esta página |
| `H` | pacote sem captura ou limite ainda não medido | §8, com o ID da lacuna |
| `V` | módulos, tamanhos e testes existentes | comando, caminho e data na §2 |
| sem marca | contrato de fio já aceito | páginas do sistema e documentação de protocolo citadas pelo repositório |

## 1. Escopo e limites

O `wyd-protocol` é o contrato de bytes do CPSock: `HEADER`, enquadramento, ofuscação, checksum,
opcodes, codec e payloads. Ele não abre socket, não mantém sessão e não decide regra de jogo.

Fronteiras preservadas:

- `wyd-net` transporta bytes; `wyd-protocol` define o que os bytes significam.
- `wyd-server` e `wyd-bots` usam os tipos públicos; não montam `HEADER` à mão.
- Tabelas geradas são artefatos de dados; não contêm regra escrita à mão.
- Payload sem captura pode existir como `H`, mas não vira contrato provado.

## 2. O que existe (`V`, 2026-12-17)

Comandos na raiz:

```bash
find crates/wyd-protocol/src -name '*.rs' -exec wc -l {} +
find crates/wyd-protocol/tests -type f
```

| Fato | Medição |
|---|---|
| arquivos em `src/` | 40 arquivos `.rs` (37 da biblioteca e 3 do comando `wyd-protocol-gerar`) |
| maior arquivo | `gerado/opcodes.rs`, com 1.489 linhas geradas; maior manual: `payload/combate.rs` (281) |
| arquivos acima de 300 linhas | nenhum escrito à mão; só a tabela gerada (`gerado/opcodes.rs`) |
| `payload/mod.rs` | 188 linhas (abaixo do teto de 300) |
| dependências de produção | nenhuma dependência externa |
| entrada versionada | `entrada/7662/opcodes.tsv` (198 opcodes) e `entrada/7662/palavras.txt` (512 bytes) |
| gerador | `src/bin/gerar/{main,entrada,render}.rs` (3 arquivos, 605 linhas, todos ≤300); comando `wyd-protocol-gerar`, gera `src/gerado/` e verifica diff com `--verificar` |
| testes | `tests/contrato.rs`, `tests/integracao.rs` e `tests/propriedade.rs`; 3 alvos, 10 `.rs` de teste e 111 testes verdes (68 lib, 34 contrato, 6 integração, 3 propriedade) |
| guardas da `P5` | `tests/qualidade/guardas.rs` (8 testes) + `tests/qualidade/guardas/regras.rs`: IO/dependências proibidos em `src/` exceto o comando em `src/bin/gerar/`, teto de 300 em todo `src/` com `src/gerado/` dispensado (prova sintética 300/301/302 determinística) e nome em português do módulo de erro (`src/erro.rs`, sem `src/error.rs`) |
| fixtures visíveis | login de conta, login de personagem, criação de personagem, ação, header-only e handshake |
| cobertura de captura | o handshake ainda não tem prova de captura completa; os payloads gerados são contrato parcial |

### 2.1 Organização atual

A `P2` separou `modelo/` (`cabecalho`, `limites`, `opcode`) e `quadro/` (`leitura`, `escrita`,
`validacao`, `campos`). A `P3` renomeou os payloads por assunto em português
(`autenticacao`, `personagem`, `combate`, `comercio`, `inventario`, `movimento`, `quest`, `cena`,
`interface`, `estado_personagem`, `entrada_em_cena`, `selecao`, `troca_de_canal`) e dividiu
`selecao`/`estado_personagem`/`entrada_em_cena` para manter os arquivos manuais ≤300 linhas; o
codec ficou com `ofuscacao`, `checksum` e `numero`, e o contrato comum de payload permanece em
`quadro/campos.rs` (que reexporta `WireField` de `codec::numero`). A validação do quadro mora em
`quadro/validacao.rs`; os caminhos históricos de `wire/` são reexportação de compatibilidade. A
`P4` isolou as tabelas em `gerado/` (`opcodes.rs` e `palavras.rs`), sem mudar bytes nem opcodes. A
`P5` adicionou `tests/propriedade.rs`, a guarda de IO/dependências e a guarda de 300 linhas em
`tests/qualidade/guardas.rs`; o roundtrip dos 28 payloads continua em
`tests/integracao/roundtrip.rs::every_ported_payload_survives_the_wire`. O comando gerador vive em
`src/bin/gerar/` e lê `entrada/7662/`; a biblioteca continua pura e a guarda de pureza dispensa apenas
esse diretório do comando.

### 2.2 Pontos de integração (`V`, 2026-12-15)

Medido por busca e leitura no código nesta data. Só entra o que tem arquivo e linha.

| Relação | Evidência no código | Estado |
|---|---|---|
| `server` → `protocol` | `crates/wyd-server/src/adaptador/entrada/cpsock/leitura.rs` importa `decode_in_place` de `codec::ofuscacao`, `AccountLogin` de `payload::autenticacao`, `WirePayload`, `INITCODE` e `PROTOCOL_VERSION` | ligado no login CPSock |
| `net` → `protocol` | `crates/wyd-net/src/protocol_bridge/mod.rs` não importa o crate; só compara o build 7662 | desligado por decisão de fronteira |
| `bots` → `protocol` | `crates/wyd-bots/src/adaptador/cliente/cpsock.rs` importa `codec::ofuscacao` e `payload::autenticacao`; os cenários HTTP continuam em `/health` e `/ready` | ligado no adaptador CPSock |
| e2e do servidor | `crates/wyd-server/tests/e2e/login_do_binario.rs:25-30` | prova os bytes do crate no binário real |
| fixtures | `tests/fixtures/cliente/{account_login,character_login,create_character,action,header_only,captura-handshake}.json` | seis casos; o handshake ainda não tem captura completa |

O crate não tem dependência de produção. Ele é consumido pelo servidor (login e wire) e pelos testes;
o `wyd-net` continua fora, como a §1 exige.

## 3. Regras de organização (`P`)

| Regra | Forma no `wyd-protocol` |
|---|---|
| uma responsabilidade por arquivo | um payload por arquivo; um codec por operação; nenhum `match` de opcode dentro de payload |
| dependência aponta para dentro | `payload` conhece `modelo`, `quadro` e `codec`; `quadro/validacao` não conhece payload concreto |
| gerado é isolado | `gerado/` só recebe arquivo de gerador; nenhum símbolo manual no mesmo arquivo |
| contrato explícito | cada payload declara opcode, tamanho, campos, versão e política de erro |
| sem IO | nenhum socket, arquivo, banco ou `tokio` em `src/`, exceto o comando gerador em `src/bin/gerar/` (fronteira de arquivo do `wyd-protocol-gerar`) |
| limite antes de alocar | `Size` é validado antes de criar buffer; payload grande não derruba o processo |
| falha segura | erro tipado para tamanho, checksum, ofuscação, opcode e campo inválido |
| teto de 300 linhas | `payload/mod.rs`, `frame.rs` e os payloads de seleção/entrada em cena foram divididos na `P2`/`P3`; a tabela gerada é a única exceção e não recebe edição manual |
| nomes em português | `Cabecalho`, `Quadro`, `Codificador`, `Decodificador`; payloads e codec por assunto em português; nomes de fio consagrados (`HEADER`, `KeyWord`) podem ficar |

### 3.1 Teto de arquivo e exceção declarada

A tabela gerada é a única exceção declarada (`Q20` = A): `gerado/opcodes.rs` tem 1.489
linhas produzidas por ferramenta, fica **fora do teto de linhas e fora da cobertura**, não recebe edição
manual e não entra no denominador. Nenhum arquivo escrito à mão em `src/` tem dispensa: a `P2` reduziu `payload/mod.rs` a 188 linhas
(era 424) e dividiu o enquadramento em `modelo/limites.rs` e `quadro/`; a `P3` dividiu
`selecao`/`estado_personagem`/`entrada_em_cena`; a guarda da `P5` varre `src/` e dispensa
`src/gerado/` (tabelas geradas, com integridade fixada em `tests/contrato/gerado.rs`). O maior
módulo manual é `payload/combate.rs`, com 281 linhas. O alvo de leitura é **150 linhas** (`Q18` = A):
passar de 150 não reprova arquivo; reprova só o teto de 300, pela guarda da fase `P5`.

## 4. Árvore-alvo (`P`)

```text
crates/wyd-protocol/
├── Cargo.toml                 # 3 alvos de teste descobertos e o binário wyd-protocol-gerar
├── entrada/7662/              # entrada versionada do gerador (versão 7662)
│   ├── opcodes.tsv            # 198 opcodes: constante, variante, wire, fluxos e observação
│   └── palavras.txt           # 512 bytes de pKeyWord
└── src/
    ├── lib.rs                 reexports e versão
    ├── erro.rs                erro de fio, com variante por camada
    ├── bin/gerar/             comando de geração (única fronteira de IO)
    │   ├── main.rs            CLI e diff de --verificar
    │   ├── entrada.rs         leitura e validação da entrada 7662
    │   └── render.rs          renderização determinística de opcodes e palavras
    ├── modelo/                tipos de valor do fio, sem IO
    │   ├── cabecalho.rs
    │   ├── opcode.rs
    │   └── limites.rs
    ├── codec/                 primitivas de transformação
    │   ├── ofuscacao.rs
    │   ├── checksum.rs
    │   └── numero.rs
    ├── payload/               contrato por assunto
    │   ├── autenticacao.rs
    │   ├── personagem.rs
    │   ├── combate.rs
    │   ├── comercio.rs
    │   ├── inventario.rs
    │   ├── movimento.rs
    │   ├── quest.rs
    │   ├── cena.rs
    │   ├── interface.rs
    │   ├── estado_personagem.rs
    │   ├── entrada_em_cena.rs
    │   ├── selecao.rs
    │   └── troca_de_canal.rs
    ├── quadro/                leitura e escrita de um quadro completo
    │   ├── leitura.rs
    │   ├── escrita.rs
    │   ├── validacao.rs
    │   └── campos.rs
    └── gerado/                somente tabelas produzidas por ferramenta
        ├── opcodes.rs
        └── palavras.rs
```

O gerador versionado é o comando Rust `wyd-protocol-gerar` em `src/bin/gerar/`, versão 7662
(`Basedef.h` e `CPSock.cpp` v7662); ele lê `entrada/7662/opcodes.tsv` e
`entrada/7662/palavras.txt`, gera `src/gerado/{opcodes,palavras}.rs` de forma determinística e
verifica diff com `cargo run -p wyd-protocol --bin wyd-protocol-gerar -- --verificar`. O gerador
histórico `deprecated/tools/protocol/gen-protocol.mjs` ficou fora desta árvore versionada. A
verificação versionada é `cargo test -p wyd-protocol --all-targets`, que executa o diff e a
integridade em `tests/contrato/gerado.rs`; o plano não edita tabela à mão.

| Camada | Responsabilidade | Limite |
|---|---|---|
| `modelo` | valores de cabeçalho, opcode e limite | não codifica payload nem abre socket |
| `codec` | ofuscação, checksum e número | não decide campo de jogo |
| `payload` | contrato de bytes por assunto | não lê socket nem guarda sessão |
| `quadro` | ler, validar e escrever um quadro | não interpreta regra de jogo |
| `gerado` | tabela gerada por ferramenta | não recebe edição manual |

### 4.1 Mapa de migração (`P`)

Uma linha por grupo de hoje. “Origem” é o que existe (`V`, §2); “destino” é arquivo da árvore de §4.

| Origem (hoje) | Destino | O que muda |
|---|---|---|
| `lib.rs` | `lib.rs` | reexports e versão |
| `wire/header.rs` | `modelo/cabecalho.rs` | valor de fio sem IO |
| `wire/opcode.rs` | `modelo/opcode.rs` | idem |
| `wire/frame.rs` (307) | `modelo/limites.rs` + `quadro/{leitura,escrita,validacao}.rs` | divide limite, leitura, escrita e validação |
| `wire/stream.rs` | `quadro/leitura.rs` | leitura de fluxo |
| `wire/mod.rs` | `quadro/*` + reexports | o módulo deixa de ser fachada; reexports de compatibilidade |
| `codec/keyword.rs` | `codec/ofuscacao.rs` | feito na `P3`: ofuscação |
| `codec/checksum.rs` | `codec/checksum.rs` | mantém nome e bytes; feito na `P3` |
| `codec/mod.rs` | `codec/numero.rs` + reexports | feito na `P3`: primitivas numéricas |
| `payload/mod.rs` (424) | `quadro/validacao.rs` + `quadro/campos.rs` + reexports | infraestrutura comum sai do payload; `payload/mod.rs` fica com 188 linhas |
| `payload/auth.rs` | `payload/autenticacao.rs` | feito na `P3`: um payload por assunto, nome em português |
| `payload/{character,combat,commerce,inventory,movement,quest,scene,ui}.rs` | `payload/{personagem,combate,comercio,inventario,movimento,quest,cena,interface}.rs` | feito na `P3`; `selection`/`mob` foram para `selecao`, `estado_personagem` e `entrada_em_cena` |
| `wire/generated/opcode_table.rs` | `gerado/opcodes.rs` | feito na `P4`: só tabela gerada |
| `codec/generated/keyword_table.rs` | `gerado/palavras.rs` | feito na `P4`: só tabela gerada |
| `error.rs` | `erro.rs` | feito (2026-12-18): módulo renomeado e reexportado em `lib.rs`; guarda de contrato `modulo_de_erro_usa_nome_em_portugues` reprova a volta de `error.rs` |

## 5. Passos

| Fase | Atividades | Critério de saída |
|---|---|---|
| `P0` inventário — **feito (2026-12-15)** | listar opcode, payload, tamanho mínimo/máximo, origem e teste de cada pacote; marcar o que não tem captura | matriz opcode → payload → fixture → estado em `wyd-docs/docs/sistemas/wyd-protocol/arquitetura/componentes.md`: 23 layouts portados, 5 fixtures sintéticas, 1 fixture de handshake vazia, 175 opcodes sem layout marcados `H` |
| `P1` testes primeiro — **feito (2026-12-15)** | transformar fixtures em contrato de encode/decode; adicionar roundtrip, limite, truncamento, checksum inválido e `Size` absurdo | `cargo test -p wyd-protocol` verde (82 na P1: 57 lib, 21 contrato, 4 integração; 83 na árvore atual); 23 payloads com roundtrip no fio e caso de erro; `Size` 8192 aceito e valores absurdos recusados |
| `P2` modelo e quadro — **feito (2026-12-15)** | extrair `modelo/` e `quadro/`; separar validação de leitura; tirar parse de payload do `mod.rs` | `modelo/{cabecalho,limites,opcode}.rs` e `quadro/{leitura,escrita,validacao,campos}.rs` criados; `payload/mod.rs` com 169 linhas; nenhum payload importa socket/IO; `cargo test -p wyd-protocol` verde (83 testes: 59 lib, 20 contrato, 4 integração) |
| `P3` codec e payload — **feito (2026-12-17)** | mover ofuscação/checksum para `codec/`; separar primitivas numéricas; um payload por assunto em arquivo próprio e nome em português; manter compatibilidade de bytes | `codec/{ofuscacao,checksum,numero}.rs` e payloads em português (com `selecao`/`estado_personagem`/`entrada_em_cena` ≤300 linhas); `tests/contrato/pacotes.rs::modulos_em_portugues_preservam_os_bytes_das_fixtures` prova os mesmos bytes das fixtures sintéticas; nenhum opcode mudou; `cargo test -p wyd-protocol --all-targets` verde (93 testes: 67 lib, 21 contrato, 5 integração), `cargo test -p wyd-server --all-targets` e `cargo test -p wyd-bots --all-targets` verdes; nenhuma captura foi inventada |
| `P4` gerado e contrato — **feito (2026-12-17)** | isolar `gerado/`; documentar gerador, versão e comando; teste de integridade das tabelas | `gerado/{opcodes,palavras}.rs` isolados; gerador histórico (`deprecated/tools/protocol/gen-protocol.mjs`, versão 7662) e comando de verificação documentados em `gerado/mod.rs`; `tests/contrato/gerado.rs` fixa digest FNV-1a das duas tabelas e reprova as pastas antigas; qualquer mudança de bytes exige atualização declarada do teste; `cargo test -p wyd-protocol --all-targets` verde (97 testes na P4: 68 lib, 23 contrato, 6 integração; 106 após a P5 e 109 após o gerador versionado) |
| `P5` paridade e guarda — **feito (2026-12-17)** | rodar roundtrip de todos os payloads; adicionar fuzz/propriedade de tamanho; guardar import de IO; guarda de 300 linhas que reprova por nome o módulo escrito à mão acima do teto, com a tabela gerada dispensada | roundtrip dos 28 payloads em `tests/integracao/roundtrip.rs`; `tests/propriedade.rs` (3 testes, xorshift determinístico) cobre `Size` válido em ida/volta, inválido com erro tipado e bytes aleatórios sem panic; `tests/qualidade/guardas.rs` (6 testes na P5; 7 após o gerador versionado) + `guardas/regras.rs` varrem `src/` contra 26 termos de IO/rede/processo/ambiente e dependências de produção, com dispensa restrita a `src/bin/gerar/`, e reprovam pelo nome o módulo manual >300 em ordem determinística (300 aceito; 301/302 reprovados; `src/gerado/` dispensado); `cargo test -p wyd-protocol --all-targets` verde (106 testes na P5; 109 após o gerador versionado: 68 lib, 32 contrato, 6 integração, 3 propriedade), `cargo test -p wyd-server --test e2e login_do_binario` verde; nenhum módulo manual de `src/` acima de 300; paridade real/golden dependem da captura A1, sem dados inventados |
| `LPRT-16` gerador versionado — **feito (2026-12-17)** | entregar o gerador próprio com entrada versionada, saída determinística e diff verificado | comando Rust `wyd-protocol-gerar` em `src/bin/gerar/` (3 `.rs`, 605 linhas, ≤300), entrada `entrada/7662/{opcodes.tsv,palavras.txt}`, saída determinística em `src/gerado/`, `--verificar` com diff e teste de reprodução/reprovação em `tests/contrato/gerado.rs`; guarda de pureza dispensa apenas `src/bin/gerar/`; `cargo test -p wyd-protocol --all-targets` verde com 111 testes no estado atual (109 na entrega) |

Em **2026-12-18** o último pendente do mapa de migração foi fechado: `src/error.rs` virou `src/erro.rs`, `lib.rs` reexporta `erro::{ErrorClass, ProtocolError}` e a guarda de contrato `modulo_de_erro_usa_nome_em_portugues` reprova a volta de `error.rs`; a suíte fica com 111 testes (68 lib, 34 contrato, 6 integração, 3 propriedade), com 5 testes em `gerado.rs` e 8 em `guardas.rs`; a revisão final (2026-12-18) adicionou o caso de uso/entrada inválida do gerador, positivou as colunas opcionais (3–5) e congelou o digest FNV-1a dos arquivos completos das tabelas, e endureceu a guarda de pureza para comentário de bloco, `use` agrupado/multilinha e `#[cfg(test)]` sem esconder produção posterior, e o plano não tem mais item pendente de camadas.

A `P3` cumpriu o critério usando as fixtures sintéticas existentes: os bytes de fixture antes/depois são idênticos e nenhum opcode mudou; o caso de captura continua `H`, sem handshake inventado.

Nenhuma fase inventa handshake. Se falta captura, a fase entrega o caso `H` com fixture simulada e
mantém a lacuna aberta.

### 5.1 Documentação que acompanha o código

A mudança de código e a página dona saem no mesmo PR. Documento desatualizado reprova a entrega; a
fase só fecha com o dono do número refletindo o crate.

| Documento | O que registra | Quando atualizar |
|---|---|---|
| [`métricas`](metricas.md) | módulos, linhas e testes medidos | toda fase que mover ou dividir arquivo |
| [`plano de testes`](plano-de-testes.md) | níveis, alvos e piso de cobertura | toda fase que criar alvo, teste ou meta |
| [`componentes`](../../../../wyd-docs/docs/sistemas/wyd-protocol/arquitetura/componentes.md) | fronteira e mapa de módulos | toda fase que mudar camada ou nome público |
| [`requisitos`](../specs/requisitos.md) | RF/RNF do contrato de fio | toda mudança de opcode ou payload |
| [`lacunas`](../../lacunas.md) | `LPRT-03`/`LPRT-06` e versão pública | toda captura nova ou decisão fechada |

## 6. Testes e cobertura

| Nível | Onde | O que prova |
|---|---|---|
| unidade | `#[cfg(test)]` no codec e no modelo | ofuscação, checksum, limite e campo inválido sem socket |
| contrato | `tests/contrato/` | tamanho, opcode, campos e bytes dourados por payload |
| integração | `tests/integracao/` | encode → decode → mesmo valor; sequência INITCODE + quadro |
| propriedade | `tests/propriedade.rs` | qualquer tamanho válido sobrevive; tamanho inválido retorna erro |
| negativo | `tests/contrato/limites.rs` | `Size` curto/longo, checksum errado, keyword errada e truncamento |
| captura | fixture de cliente | bytes reais; sem captura, marcar `H` e não promover |
| e2e | `cargo test -p wyd-server --test e2e login_do_binario` | os bytes do crate no binário real |

Metas de cobertura: **85% de linha** no código escrito à mão e **100% dos opcodes públicos** com
caso de sucesso, recusa e limite; tabelas geradas ficam fora do denominador. Medir com
`cargo llvm-cov -p wyd-protocol --ignore-filename-regex 'gerado'`. Não usar `unsafe` para
“ganhar” performance; a prova principal é o vetor de bytes. O piso aplicado no CI, o recorte e o que
fica fora da conta estão em
[`medicao-de-cobertura-dos-oito.md`](../../../medicao-de-cobertura-dos-oito.md) §2 e §3. Decidido em
2026-12-14 (`Q7` = A): o crate ganha entrada na matriz com o gerado fora do denominador
e piso de 85% de linha, na fase `P0`.

## 7. Variáveis de ambiente e contratos

**Variáveis de ambiente:** nenhuma. O `wyd-protocol` não lê `.env`, arquivo ou ambiente de
processo. Versão, limites e tabela são constantes compiladas; a configuração de socket pertence ao
`wyd-server`, dono das variáveis, e o `wyd-net` recebe os valores por struct. Isso mantém o contrato
de bytes independente da máquina.

- A versão do protocolo é constante pública; mudança exige registro no dono do protocolo.
- `wyd-server`, `wyd-net` e `wyd-bots` são consumidores; renomear tipo público exige atualização
  dos três no mesmo PR.
- Nenhuma credencial ou token entra em fixture; fixture de login usa conta de teste descartável.

## 8. Riscos e decisões abertas (`H`/`P`)

| Risco/decisão | Efeito | Mitigação |
|---|---|---|
| payload sem captura virar “verdade” | cliente real rejeita bytes | matriz marca `H`; teste de servidor real é a promoção |
| tabela gerada editada à mão | próxima geração apaga correção | `gerado/` só por ferramenta; diff revisado |
| `payload/mod.rs` continuar central | arquivo grande e conflito constante | `P2` divide por assunto e reexporta sem alias |
| limite ausente antes de alocar | pacote hostil consome memória | validação no quadro antes do buffer |
| fixture inventada | teste prova Hipótese, não cliente | cada fixture aponta origem e data |

Decisão do dono: respondida em 2026-12-14 — o registro está em
[`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.1; nenhuma decisão segue aberta
nesta página. A `P3` foi executada em 2026-12-17 com as fixtures sintéticas, preservando os mesmos
bytes e sem inventar handshake; a captura A1 do `WYD.exe` 7662 (opção A da §9.1, com `ECAP` e o peer
A1) foi executada em 2026-12-21 (F-login/F-personagem/F-cena em 2026-12-20), mas a prova em golden e a
promoção do caso `H` seguem pendentes de segunda leitura independente e anonimização; a `P4` e a `P5` foram
executadas em 2026-12-17 e o gerador próprio versionado (`LPRT-16`) foi entregue em 2026-12-17: o plano
`P0`–`P5` está concluído; a paridade real em golden depende da aceitação da captura A1 (segunda leitura independente e anonimização), sem dados inventados.

## 9. Alinhamento com o jogo

O protocolo cobre os assuntos do manual sem incorporar regra de jogo:

| Assunto | Payload (nomes em português após a `P3`) | Regra que fica fora |
|---|---|---|
| login e seleção | `autenticacao`, `personagem`, `selecao`, `entrada_em_cena` | autenticação e sessão são do `wyd-server` |
| combate e skills | `combate` | fórmula é do `wyd-sim`/`wyd-core` |
| inventário, item e comércio | `inventario`, `comercio` | custódia e economia são do banco/core |
| movimento e cena | `movimento`, `cena` | colisão e pathfinding são do `wyd-core` |
| quests | `quest` | estado da quest é do `wyd-core`/banco |
| interface | `interface` | texto e layout são do cliente |

Itens, classes, mapas, NPCs e mobs entram como identificadores de payload, nunca como catálogo
embutido no crate. Skills, quests, economia e progressão seguem o mesmo limite. Não há raça
jogável; o payload carrega classe/linhagem, não raça. A regra desses sistemas fica no
`wyd-core`/`wyd-sim`/`wyd-db`.

**Herança dos três pilotos:** camadas e fronteira (§3/§4), mapa de migração (§4.1) e citação de GAP
por seção e item (`Q13` = A) são exigência deste plano. A auditoria de organização de `wyd-db`,
`wyd-admin` e `wyd-portal` é referência de leitura, não cópia.

**GAPs do inventário aplicáveis (`GAP_INVENTORY`, lido em 2026-12-14):** o `GAP_INVENTORY` cobre DB/admin/portal, não este crate. Valem
como dívida transversal: `wyd-portal`, “Próximos passos medidos” item 3 (cobertura de 85% e testes
de integração pendentes); `wyd-admin`, “Gaps / pendências” 5; `wyd-portal`, “Gaps / pendências” 5;
e `wyd-db`, “Gaps / pendências” 10 (teto de 300 linhas). O débito próprio do protocolo é a captura
do handshake (`LPRT-03`/`LPRT-06`), citado na §8 e mantido fora do inventário até ser medido.

## 10. Definição de pronto e o que não entra

Pronto quando: cada payload tem contrato, bytes dourados, caso de erro e limite; tabelas geradas
estão isoladas; o crate continua sem IO; o `payload/mod.rs` não é o ponto de toda mudança.

Não entra: socket, sessão, autenticação, captura de cliente ou regra de jogo. O gerador versionado
(`LPRT-16`) foi implementado como complemento do contrato de tabelas (`src/bin/gerar/` e
`entrada/7662/`), sem invadir o caminho puro da biblioteca. A captura é
insumo do `wyd-client`: a §6 lê a captura já registrada no e2e `login_do_binario`, e a §8 lista
`LPRT-03`/`LPRT-06` como prova a obter fora deste plano — o protocolo não opera a captura. A decisão
de 2026-12-14 (opção A, §9.1 do checklist) usa `ECAP` e o peer A1 com o cliente 7662, e a segunda
leitura de QA fica no protocolo; o operador e a janela são do dono, que executa a captura. A `P3` foi
executada em 2026-12-17 sem inventar handshake; a `P4` isolou `gerado/` em 2026-12-17 com teste de
integridade e a `P5` entregou propriedade/fuzz e guardas em 2026-12-17, fechando o plano `P0`–`P5`.
A captura A1 foi executada em 2026-12-21, mas o aceite/golden segue pendente de segunda leitura independente e anonimização; o gerador versionado e o diff já estão
implementados, sem dados inventados.
