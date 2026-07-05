#!/usr/bin/env bash
set -euo pipefail

if [[ "${TJARVIS_CONFIRM_CLEAN:-}" != "YES" ]]; then
  echo "Refusing destructive cleanup. Set TJARVIS_CONFIRM_CLEAN=YES to continue."
  exit 1
fi

echo "== Stopping TJARVIS-like systemd services =="
mapfile -t SERVICES < <(systemctl list-units --type=service --all --no-legend | awk '{print $1}' | grep -Ei 'tjarvis|discord-bot|tjarvis-bot|rust-bot' || true)
for svc in "${SERVICES[@]:-}"; do
  echo "Stopping/disabling $svc"
  sudo systemctl stop "$svc" || true
  sudo systemctl disable "$svc" || true
done

echo "== Docker cleanup =="
if command -v docker >/dev/null; then
  echo "Stopping all containers"
  docker ps -aq | xargs -r docker stop || true
  echo "Removing all containers"
  docker ps -aq | xargs -r docker rm -f || true
  echo "Removing unused images/networks/build cache"
  docker system prune -af || true
  echo "Removing all volumes"
  docker volume ls -q | xargs -r docker volume rm || true
else
  echo "Docker not installed; skipping Docker object cleanup"
fi

echo "== Removing known old project runtime directories =="
for dir in "$HOME/tjarvis" "$HOME/TJARVIS" "$HOME/tjarvis-old" "/opt/tjarvis"; do
  if [[ -e "$dir" ]]; then
    echo "Removing $dir"
    sudo rm -rf "$dir"
  fi
done

echo "== Cleanup complete =="
echo "Tailscale and SSH were not intentionally modified. Verify access before closing your current terminal."
