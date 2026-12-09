# Imagem do portal Next.js (estrutura inicial de 2026-11-26).
#
# Contexto: a raiz do repositório, como as demais imagens do `wyd-ops/`; o
# `.dockerignore` da raiz mantém `node_modules`, `.next` e o cliente fora do contexto.
#
#   docker build -f wyd-ops/wyd-portal.Dockerfile -t wyd/portal:dev .

FROM node:26-alpine@sha256:6bd9ab43c0ec0190ca7b2d193906cb8b7edf6e7f4afa43ddeccd6452710bffb5 AS deps
WORKDIR /app
COPY wyd-portal/package.json wyd-portal/package-lock.json ./
# Cache do BuildKit: o tarball do npm não se baixa de novo quando só o código muda.
RUN --mount=type=cache,target=/root/.npm npm ci

FROM node:26-alpine@sha256:6bd9ab43c0ec0190ca7b2d193906cb8b7edf6e7f4afa43ddeccd6452710bffb5 AS build
WORKDIR /app
COPY --from=deps /app/node_modules ./node_modules
COPY wyd-portal/ ./
# Sem mount em `.next/cache`: o build escreve muitos arquivos e o mount custou +16 s
# na medição de 2026-12-09; o cache do npm acima já evita o download.
RUN npm run build

FROM node:26-alpine@sha256:6bd9ab43c0ec0190ca7b2d193906cb8b7edf6e7f4afa43ddeccd6452710bffb5 AS runtime
WORKDIR /app
ENV NODE_ENV=production \
    PORT=3000 \
    HOSTNAME=0.0.0.0
# A base pinada pode envelhecer entre builds; o scan de CVE do CI exige o
# openssl corrigido que o repositório Alpine já publica. O estágio se chama
# `runtime` porque o CI o exclui do cache de camada: camada cacheada mantém o
# índice antigo e a correção nunca entra na imagem (medido em 2026-12-09).
RUN apk update && apk upgrade --no-cache
RUN addgroup -S wyd && adduser -S wyd -G wyd
COPY --from=build --chown=wyd:wyd /app/.next/standalone ./
COPY --from=build --chown=wyd:wyd /app/.next/static ./.next/static
COPY --from=build --chown=wyd:wyd /app/public ./public
USER wyd
EXPOSE 3000
# `/api/health` responde 200 quando o banco responde e 503 quando não; a home devolve 500
# se o DSN faltar, e um healthcheck nela confundiria ambiente faltando com aplicação quebrada.
HEALTHCHECK --interval=10s --timeout=3s --start-period=15s --retries=3 \
    CMD ["node", "-e", "fetch('http://127.0.0.1:3000/api/health').then(r=>process.exit(r.ok?0:1)).catch(()=>process.exit(1))"]
CMD ["node", "server.js"]
