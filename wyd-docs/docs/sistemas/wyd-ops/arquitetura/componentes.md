> Pergunta: "quais unidades de código o `wyd-ops` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-ops`
> Dono: equipe do wyd-ops

**Estado:** proposto.

## `ci`

- **Responsabilidade:** pipelines de CI (build, teste, cobertura e build do site).
- **API:** workflows em `.github/workflows/` e actions em `.github/actions/`.
- **Invariantes:** boas práticas GitHub Actions; permissões mínimas; pin por SHA de terceiros.
- **Depende de:** todos os sistemas.
- **Testes:** workflow verde em PR.
- **Risco:** alto — é a verificação.

## `imagem`

- **Responsabilidade:** imagem Docker do servidor e do site.
- **API:** Dockerfiles em `wyd-ops/` e Compose.
- **Invariantes:** reproduzível; sem segredo na imagem.
- **Depende de:** `wyd-server`, `wyd-docs`.
- **Testes:** build de imagem; smoke test.
- **Risco:** médio.

## `ambiente`

- **Responsabilidade:** ambientes (dev, homologação, produção) e provisionamento.
- **API:** scripts e Compose de ambiente.
- **Invariantes:** ambiente descartável por execução em CI; sem estado global.
- **Depende de:** `wyd-db`, `wyd-server`.
- **Testes:** up/down; seed aplicado.
- **Risco:** médio.

## `monitoramento`

- **Responsabilidade:** Prometheus, Loki, métricas e logs de metadados.
- **API:** configuração de coleta.
- **Invariantes:** sem payload/PII em log; fonte externa.
- **Depende de:** `wyd-server`, `wyd-net`.
- **Testes:** métricas presentes; log sem payload.
- **Risco:** médio.

## `segredos`

- **Responsabilidade:** emissão e rotação de segredos (tokens, chaves).
- **API:** secret store do GitHub/ambiente.
- **Invariantes:** nunca em código; rotação documentada.
- **Depende de:** nenhum.
- **Testes:** varredura de segredo no repo.
- **Risco:** alto — segurança.

## `deploy`

- **Responsabilidade:** deploy contínuo (Pages, servidor, launcher).
- **API:** workflows de deploy.
- **Invariantes:** rollback validado; permissões mínimas.
- **Depende de:** `ci`, `imagem`.
- **Testes:** deploy em staging; rollback.
- **Risco:** alto.

## `dashboard`

- **Responsabilidade:** dashboard do sistema (`wyd-ops-0.1.0.md`).
- **API:** documento dono.
- **Invariantes:** mede páginas, requisitos, issues e verificação.
- **Depende de:** todos.
- **Testes:** revisão de contagem.
- **Risco:** baixo.

## Árvore de código e de teste

```text
.github/
├── workflows/ # ci.yml, _rust.yml, _cobertura.yml, _notificar.yml, pages.yml, release.yml, issue-status.yml
└── actions/ # actions compostas
wyd-ops/
├── *.Dockerfile # docs, server, admin e portal
├── deny.toml
└── scripts/ # ci/, notificacao/ e pre-commit/
```

*Página de arquitetura. Não há crate Rust nem pacote Python do projeto em `wyd-ops/`; o que existe são workflows, actions, Dockerfiles e scripts.*
