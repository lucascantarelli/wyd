# `wyd-docs` — lacunas e decisões (registro único)

> **Estado:** registro vivo. Este é o único lugar onde uma lacuna do site oficial tem dono, impacto, marco e estado.
>
> **O que este arquivo cobre:** as **14 lacunas** `LPDOC-01`–`LPDOC-14`: **0 bloqueadas** e **14 fechadas**.
>
> **O que este arquivo não é:** não decide. A decisão mora no documento dono ou em ADR; aqui fica a linha fechada com a evidência.

---

## 0. Como ler

### 0.1 Estados

| Estado | Significado |
|---|---|
| **fechada** | decidida ou produzida, com a evidência citada |
| **bloqueada** | falta decisão, execução ou evidência; a linha nomeia o dono e o documento |

### 0.2 Marcos

| Marco | Significa |
|---|---|
| **A** | antes de aprovar este plano |
| **P1** | antes da primeira publicação em ambiente público |
| **P2** | antes de o site receber página de sistema novo |
| **P3** | antes de a documentação ser citada como referência externa |

### 0.3 Donos

| Dono | Decide |
|---|---|
| **operação** | hospedagem, permissão, domínio, deploy |
| **documentação** | padrão editorial, revisão, o que publica |
| **arquitetura** | forma da montagem, URL, versionamento, sintaxe |
| **produto** | o que o visitante vê e em que idioma |

---

## 1. Situação em uma linha

| Grupo | Lacunas | Bloqueadas | Fechadas |
|---|---:|---:|---:|
| Publicação e infraestrutura | 3 | 0 | 3 (`LPDOC-01`, `LPDOC-04`, `LPDOC-08`) |
| Conteúdo publicado | 3 | 0 | 3 (`LPDOC-02`, `LPDOC-03`, `LPDOC-09`) |
| URL, versão e idioma | 3 | 0 | 3 (`LPDOC-05`, `LPDOC-06`, `LPDOC-07`) |
| Ferramenta e sintaxe | 5 | 0 | 5 (`LPDOC-10`, `LPDOC-11`, `LPDOC-12`, `LPDOC-13`, `LPDOC-14`) |
| **Total** | **14** | **0** | **14** |

---

## 2. Decisões vigentes

### 2.1 Publicação e infraestrutura

- **`LPDOC-01` — publicação canônica:** GitHub Pages com publicação contínua; rollback e restauração validados no fluxo de publicação.
- **`LPDOC-04` — domínio:** sem domínio próprio na `0.1.0`; o site publica em `https://lucascantarelli.github.io/wyd/`.
- **`LPDOC-08` — sistema novo:** arquitetura aprova nome, fronteira e entrada no site; documentação publica a página.

### 2.2 Conteúdo publicado

- **`LPDOC-02` — processo interno:** `AGENTS.md` e o panorama não são publicados no site.
- **`LPDOC-03` — estado `proposto`:** publica-se com aviso visível no topo.
- **`LPDOC-09` — dicionário do banco:** o site publica uma página por tabela; as 109 páginas planejadas existem.

### 2.3 URL, versão e idioma

- **`LPDOC-05` — versionamento:** só a branch, sem árvore `/1.0.0/`.
- **`LPDOC-06` — redirect:** renomear página publicada exige redirect em `wyd-docs/redirects.tsv`.
- **`LPDOC-07` — idioma:** só pt-BR na `0.1.0`.

### 2.4 Ferramenta e sintaxe

- **`LPDOC-10` — catálogo gerado:** não há catálogo gerado na `0.1.0`.
- **`LPDOC-11` — gerador:** Zensical `0.1.x` fixado em `wyd-docs/uv.lock`; atualização validada por `make doc-build`.
- **`LPDOC-12` — ambiente do build:** `make doc-build` com Zensical; roda em Linux e Windows.
- **`LPDOC-13` — busca:** não há busca de texto completo na `0.1.0`; o site tem navegação e busca do Zensical.
- **`LPDOC-14` — sintaxe:** Markdown/GFM suportado pelo Zensical, sem ponte de compatibilidade.

---

## 3. Como uma lacuna fecha

1. O dono decide e a decisão é escrita no documento dono (ou em ADR, se muda forma do site, URL ou operação).
2. A linha ganha `fechada`, data e evidência.
3. O plano diretor (§10) e a automação dependente são atualizados na mesma entrega.
4. Lacuna que muda de escopo ganha estado `retirada`, com motivo e data; o ID não é reaproveitado.
