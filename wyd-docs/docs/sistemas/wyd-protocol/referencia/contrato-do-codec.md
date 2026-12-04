> Pergunta: "qual é o contrato do codec — tipos, entradas, saídas, erros e limites — e o que ainda não é fato?"
> Público: Desenvolvedor do `wyd-protocol`, `wyd-net` e `wyd-core`
> Dono: equipe do wyd-protocol
> Base: [componentes](../arquitetura/componentes.md); `requisitos.md` `RF-PRT`/`RNF-PRT`; `lacunas.md` §2; plano diretor §1.4
> Revisado em: 2026-12-04

**Estado:** proposto (2026-11-30); **unidades implementadas em 2026-12-04** (`V`, 23 `.rs` e 20 funções
públicas). A tabela descreve a API realizada; o que falta é o golden de captura que prova os offsets do
handshake (`LPRT-03`/`LPRT-06`).

Esta página é a **consulta rápida** do contrato do crate. Ela não é dona de offset, largura ou terminador:
esses fatos pertencem às páginas de `wire/` e `payloads/` e só valem com golden — nenhuma delas existe
ainda (`wyd-protocol-1.0.0.md` §4 é teto). O que falta provar está em §3; quando a falta é decisão, o
`LPRT-nn` está nomeado; quando é byte, o que falta é golden.

## 1. Superfície planejada (`P`)

| Unidade | API | Invariante | Prova exigida |
|---|---|---|---|
| `wire` | `Header`, `Frame`; leitura/escrita offset a offset | `HEADER_SIZE = 12` (`H`, sem golden); pacote parcial/colado é estado, não panic | golden de header e de enquadramento |
| `codec` | `decode(buf) -> Frame`, `encode(frame) -> bytes`, `checksum(buf) -> u8` | stateless, sem I/O, sem `unsafe`, erro tipado | roundtrip, checksum inválido, exemplo numérico |
| `payload` | um tipo por mensagem; `decode(bytes) -> Payload`, `encode(payload) -> bytes` | payload tipado e validado; bytes crus não saem | golden por família, faixa violada |
| `error` | `HeaderError`, `TransformError`, `PayloadError` | classe recuperável/fatal; o crate classifica, `wyd-net` reage | mapeamento de cada variante |
| `generated` | `Opcode`, `KEY_TABLE` e o gerador | saída determinística; diff no CI; total medido do gerador | reprodutibilidade e matriz de capacidade |

A taxonomia de erro foi decidida em 2026-11-20 (`LPRT-13`): três famílias, cada uma classificada em
recuperável ou fatal, e nenhuma reação de conexão decidida dentro do crate.

## 2. Fronteira com os consumidores

| Consumidor | O que recebe | O que fornece | Dono da forma |
|---|---|---|---|
| `wyd-net` | `decode`/`encode`, erro tipado, política de checksum | buffer completo por conexão, descarte e limite de conexão | `wyd-protocol` (forma), `wyd-net` (reação) |
| `wyd-core` | payload tipado por família, já validado em faixa | semântica do campo e efeito no tick | `wyd-core` |
| `wyd-server` | frame decodificado e roteável por `Type` | composição do processo e ordem de despacho | `wyd-net` |
| `wyd-bots` | o mesmo codec, em modo cliente | cenário que exercita o fio | `wyd-protocol` |
| `wyd-client` | nada — o crate não fala com o cliente | captura de referência e `strdef.bin` para nome de mensagem | `wyd-ops` (processo de captura) |

Regra da fronteira: **payloads atravessam tipados e validados**; se um consumidor precisa de offset, o
contrato está incompleto (`LPRT-18`, 2026-11-20).

## 3. Decidido × provado

| Assunto | Decidido (data) | Provado? |
|---|---|---|
| Checksum divergente | recusar, sem modo tolerante (`LPRT-02`, 2026-11-20) | não: falta golden de frame corrompido |
| Leitura do fio | explícita, sem `unsafe` (`LPRT-05`, 2026-11-20) | não: offsets seguem `H` (`LPRT-03`) |
| Limite de frame | `Size = 8192` aceito; acima, erro tipado (`LPRT-07`, 2026-11-20) | não: borda exige golden (`LPRT-10`) |
| `Type` desconhecido | `UnknownType` tipado; reação é de `wyd-net` (`LPRT-08`, 2026-11-20) | não: sem teste de `UnknownType` |
| Payload | tipado e validado; bytes crus não saem (`LPRT-18`, 2026-11-20) | não: golden por família (`LPRT-06`) |
| Ofuscação | XOR por tabela; não é criptografia, checksum não é MAC (`LPRT-17`, 2026-11-20) | não: exemplo numérico de 8 bits exige golden |
| Strings | sem transcodificação; bytes de tamanho fixo declarado (`LPRT-06`, 2026-11-20) | **bloqueada como prova** |
| `KeyWord` | recebida do chamador, origem não assumida (`LPRT-03`, 2026-11-20) | **bloqueada como prova** |
| Catálogo | escrito à mão sobre tabela gerada; total medido do gerador (`LPRT-20`, 2026-11-20) | não: gerador não existe |

As duas linhas bloqueadas não têm captura: não existe `ECAP`/`PEER-A1` operado, então não há tráfego
legítimo do cliente para observar. O desbloqueio nomeado está em `lacunas.md` §2. As demais linhas com
“não” não são lacuna aberta: a decisão fechou, e o que falta é golden — o processo de captura está
aprovado (`LPRT-10`) e não executado.

## 4. O que esta referência não decide

| Assunto | Dono |
|---|---|
| Roteamento, sessão, timeout e rate-limit | `wyd-net` |
| Regra de jogo, dano, EXP e drop | `wyd-core` / `wyd-sim` |
| Captura em produção e ferramenta de captura | `wyd-ops` / `wyd-client` |
| Offset, tipo e terminador de cada campo | páginas de `wire/` e `payloads/`, com golden |
| Total de opcodes publicado | gerador novo, com proveniência por linha (`LPRT-16`, `LPRT-20`) |

## 5. Erros: o que o chamador pode assumir

1. **Nenhum panic em decode** (`RNF-PRT-003`): entrada hostil até o limite produz erro, não queda.
2. **Nenhum `unsafe`** na leitura do fio (`RNF-PRT-002`).
3. **Determinismo** (`RNF-PRT-001`): o mesmo input produz o mesmo output em qualquer plataforma.
4. **Erro classificado**: o crate diz se é recuperável ou fatal; a política de conexão não é dele.
5. **Sem vazamento de bytes**: o chamador recebe tipo validado, nunca fatia crua do buffer.

A prova de cada um é o alvo de teste correspondente em [guia de uso e teste](../guia/uso-e-teste.md) §3,
e nenhum deles tem arquivo hoje.
