#!/usr/bin/env bash
set -euo pipefail

if [[ "${TJARVIS_CONFIRM_CLEAN:-}" != "YES" ]]; then
  echo "Refusing to clean. Set TJARVIS_CONFIRM_CLEAN=YES to continue."
  exit 1
fi

echo "Cleaning only TJARVIS-labelled/named Docker resources and project daemons."

# Stop/remove containers with TJARVIS labels or names.
docker ps -a --format '{{.ID}} {{.Names}}' | awk 'tolower($2) ~ /tjarvis|discord-bot|rust-bot/ {print $1}' | xargs -r docker rm -f

docker ps -a --filter 'label=com.tjarvis.project=tjarvis' -q | xargs -r docker rm -f

# Remove TJARVIS labelled volumes/networks/images only.
docker volume ls --filter 'label=com.tjarvis.project=tjarvis' -q | xargs -r docker volume rm
docker network ls --filter 'label=com.tjarvis.project=tjarvis' -q | xargs -r docker network rm
docker images --filter 'label=com.tjarvis.project=tjarvis' -q | xargs -r docker rmi -f

# Optional systemd user/system services by known names only.
sudo systemctl stop tjarvis.service tjarvis-bot.service tjarvis-api.service tjarvis-worker.service 2>/dev/null || true
sudo systemctl disable tjarvis.service tjarvis-bot.service tjarvis-api.service tjarvis-worker.service 2>/dev/null || true

echo "TJARVIS-only cleanup complete. Tailscale/SSH are untouched."
