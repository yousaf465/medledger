#!/usr/bin/env bash
# Install the published MedLedger 2.3.0 image on an existing Docker/Dockge host.
set -Eeuo pipefail
umask 077
VERSION=2.3.0
REPO=yousaf465/medledger
IMAGE="ghcr.io/$REPO:$VERSION"
TARGET="${MEDLEDGER_STACK_DIR:-/opt/stacks/medledger-server}"
PORT="${MEDLEDGER_PORT:-8085}"
MODE="${1:-}"
die(){ printf '%s\n' "$*" >&2; exit 1; }
[[ "$MODE" == '' || "$MODE" == --upgrade ]] || die 'Usage: bash install.sh [--upgrade]'
[[ "$TARGET" == /* && "$TARGET" != / ]] || die 'Use an absolute stack directory.'
for cmd in docker curl sha256sum gzip; do command -v "$cmd" >/dev/null || die "Install $cmd first."; done
docker info >/dev/null 2>&1 || die 'Run on the Docker host with access to Docker (usually its root console).'
docker compose version >/dev/null || die 'Docker Compose v2 is required.'
arch=$(docker info --format '{{.Architecture}}')
[[ "$arch" == x86_64 || "$arch" == amd64 ]] || die 'This release image supports x86-64/amd64 only.'
if [[ "$MODE" == --upgrade ]]; then
  [[ -f "$TARGET/compose.yaml" && -f "$TARGET/.env" ]] || die 'Existing compose.yaml and .env are required for upgrade.'
  if [[ -e "$TARGET/compose.override.yaml" ]] && ! grep -q '^# Managed by MedLedger installer$' "$TARGET/compose.override.yaml"; then
    die 'An existing custom compose.override.yaml needs manual review; nothing changed.'
  fi
else
  [[ ! -e "$TARGET" ]] || die 'An existing stack was found. To upgrade it while preserving data, run with --upgrade.'
  [[ -z "$(docker volume ls -q --filter name=medledger-server_medledger-data)" ]] || die 'An existing clinic volume was found. Recover its original stack instead of creating another.'
  [[ "$PORT" =~ ^[0-9]{1,5}$ ]] || die 'Invalid port.'
  PORT=$((10#$PORT)); (( PORT>0 && PORT<=65535 )) || die 'Invalid port.'
  if command -v ss >/dev/null && ss -H -ltn "sport = :$PORT" | grep -q .; then die "Port $PORT is occupied."; fi
fi
temp=$(mktemp -d)
trap 'rm -rf -- "$temp"' EXIT
trap 'printf "Installation stopped. Clinic data was not deleted. Check the error above.\n" >&2' ERR
printf 'Downloading MedLedger %s…\n' "$VERSION"
if ! docker pull "$IMAGE"; then
  printf 'Registry pull unavailable; downloading the same image from GitHub Releases…\n'
  base="https://github.com/$REPO/releases/download/v$VERSION"
  curl --fail --location --retry 3 "$base/SHA256SUMS" -o "$temp/SHA256SUMS"
  curl --fail --location --retry 3 "$base/MedLedger-Docker-amd64.tar.gz" -o "$temp/MedLedger-Docker-amd64.tar.gz"
  (cd "$temp"; awk '$2 == "MedLedger-Docker-amd64.tar.gz" {print}' SHA256SUMS > image.sha256; [[ -s image.sha256 ]]; sha256sum -c image.sha256)
  gzip -dc "$temp/MedLedger-Docker-amd64.tar.gz" | docker load
fi
docker image inspect "$IMAGE" >/dev/null
if [[ "$MODE" == --upgrade ]]; then
  cd "$TARGET"
  docker compose config --services | grep -qx medledger || die 'No medledger service in the existing stack.'
  cid=$(docker compose ps -a -q medledger)
  [[ -n "$cid" ]] || die 'Existing container not found; inspect the stack before upgrading.'
  backup="/var/backups/medledger/$(date -u +%Y%m%dT%H%M%SZ)"
  mkdir -p -m 700 /var/backups/medledger
  mkdir -m 700 -- "$backup"
  cp compose.yaml .env "$backup/"
  [[ ! -f compose.override.yaml ]] || cp compose.override.yaml "$backup/"
  docker compose stop medledger
  mkdir "$backup/data"
  docker cp "$cid:/data/." "$backup/data/"
  printf 'Stopped-server data and configuration backup: %s\n' "$backup"
  printf '# Managed by MedLedger installer\nservices:\n  medledger:\n    image: %s\n' "$IMAGE" > compose.override.yaml
else
  mkdir -p -- "$(dirname "$TARGET")"
  mkdir -- "$TARGET"
  cd "$TARGET"
  password=$(od -An -N24 -tx1 /dev/urandom | tr -d ' \n')
  [[ ${#password} == 48 ]] || die 'Password generation failed.'
  printf 'MEDLEDGER_USERNAME=admin\nMEDLEDGER_PASSWORD=%s\nWEB_PORT=%s\nBIND_IP=0.0.0.0\nPUBLIC_URL=\n' "$password" "$PORT" > .env
  unset password
  chmod 600 .env
  cat > compose.yaml <<'YAML'
name: medledger-server
services:
  medledger:
    image: ghcr.io/yousaf465/medledger:2.3.0
    restart: unless-stopped
    init: true
    ports:
      - "${BIND_IP:-127.0.0.1}:${WEB_PORT:-8085}:8080"
    environment:
      MEDLEDGER_USERNAME: ${MEDLEDGER_USERNAME:-admin}
      MEDLEDGER_PASSWORD: ${MEDLEDGER_PASSWORD:?Set a password}
      PUBLIC_URL: ${PUBLIC_URL:-}
      TZ: Asia/Karachi
    volumes:
      - medledger-data:/data
    read_only: true
    tmpfs:
      - /tmp:size=32m,mode=1777
    cap_drop: [ALL]
    security_opt: [no-new-privileges:true]
    stop_grace_period: 30s
volumes:
  medledger-data:
YAML
fi
docker compose up -d --no-build --pull never medledger
ok=0
for ((i=0;i<45;i++)); do
  if docker compose exec -T medledger node -e 'fetch("http://127.0.0.1:8080/healthz").then(r=>process.exit(r.ok?0:1)).catch(()=>process.exit(1))' >/dev/null 2>&1; then ok=1;break;fi
  sleep 2
done
if (( !ok )); then docker compose logs --tail=60 medledger;die 'Startup check failed. Keep the backup and inspect logs.';fi
printf '\nMedLedger is running. Published port:\n'
docker compose port medledger 8080
printf 'Login credentials: %s/.env\nIn Dockge, choose Scan Stacks Folder.\n' "$TARGET"
printf 'Existing records and account data are kept. Use HTTPS or an encrypted private network for remote access.\n'
