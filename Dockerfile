FROM node:24.22.3-bookworm-slim AS build
WORKDIR /build
COPY package.json package-lock.json ./
RUN npm ci --ignore-scripts --no-audit --no-fund
COPY . .
RUN node web/build.cjs && node --test web/test.cjs central-test.cjs accounts-test.cjs medical-test.cjs drive-backup-test.cjs medicine-import-test.cjs

FROM node:24.22.3-bookworm-slim
ENV NODE_ENV=production PORT=8080 DATA_DIR=/data
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends rclone ca-certificates && rm -rf /var/lib/apt/lists/*
RUN mkdir -p /data /app/web && chown -R node:node /data /app
COPY --from=build --chown=node:node /build/web-dist ./web-dist
COPY --from=build --chown=node:node /build/web/server.cjs ./web/server.cjs
COPY --from=build --chown=node:node /build/docker-backup.cjs ./docker-backup.cjs
COPY --from=build --chown=node:node /build/drive-backup.cjs ./drive-backup.cjs
COPY --from=build --chown=node:node /build/medical.cjs /build/medical-files.cjs /build/accounts.cjs /build/store.cjs /build/model.cjs /build/replication.cjs /build/central-core.cjs /build/corrections.cjs /build/sync.cjs ./
USER node
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 CMD node -e "fetch('http://127.0.0.1:8080/healthz').then(r=>process.exit(r.ok?0:1)).catch(()=>process.exit(1))"
CMD ["node","web/server.cjs"]
