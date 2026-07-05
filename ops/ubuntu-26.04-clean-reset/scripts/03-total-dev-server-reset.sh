#!/usr/bin/env bash
set -euo pipefail

cat <<'WARN'
WARNING: TOTAL DEV SERVER RESET

This removes ALL Docker containers, images, build cache, networks, and volumes on this server.
Only run this if the server is disposable or intentionally being reset purely for TJARVIS.

This script does not intentionally remove SSH or Tailscale.
WARN

if [[ "${TJARVIS_CONFIRM_TOTAL_RESET:-}" != "YES_I_UNDERSTAND" ]]; then
  echo "Refusing total reset. Set TJARVIS_CONFIRM_TOTAL_RESET=YES_I_UNDERSTAND to continue."
  exit 1
fi

echo "Stopping/removing all Docker containers..."
docker ps -aq | xargs -r docker rm -f

echo "Pruning all Docker images/build cache/networks..."
docker system prune -af

echo "Removing all Docker volumes..."
docker volume ls -q | xargs -r docker volume rm

echo "Total dev-server Docker reset complete. Tailscale/SSH are untouched."
