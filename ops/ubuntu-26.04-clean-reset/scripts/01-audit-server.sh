#!/usr/bin/env bash
set -euo pipefail

echo "== TJARVIS server audit =="
date
hostnamectl || true
uname -a

echo "\n== Disk =="
df -h
lsblk || true

echo "\n== Memory =="
free -h

echo "\n== CPU =="
lscpu | sed -n '1,40p' || true

echo "\n== Tailscale =="
command -v tailscale >/dev/null && tailscale status || echo "tailscale not found"

echo "\n== Docker =="
command -v docker >/dev/null && docker ps -a || echo "docker not found"
command -v docker >/dev/null && docker system df || true

echo "\n== Rust/Cargo =="
command -v rustc >/dev/null && rustc --version || echo "rustc not found"
command -v cargo >/dev/null && cargo --version || echo "cargo not found"

echo "\n== Systemd TJARVIS-like services =="
systemctl list-units --type=service --all | grep -Ei 'tjarvis|discord|bot|rust' || true

echo "\n== Listening ports =="
ss -tulpn || true
