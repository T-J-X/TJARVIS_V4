#!/usr/bin/env bash
set -euo pipefail

echo "== Updating apt indexes =="
sudo apt-get update

echo "== Installing base packages =="
sudo apt-get install -y \
  ca-certificates \
  curl \
  git \
  jq \
  build-essential \
  pkg-config \
  libssl-dev \
  lsb-release \
  gnupg \
  unzip \
  htop \
  tmux

echo "== Verifying Docker =="
if ! command -v docker >/dev/null; then
  echo "Docker not found. Install Docker Engine using Docker's official Ubuntu instructions."
else
  docker --version
fi

echo "== Installing Rust toolchain if missing =="
if ! command -v rustup >/dev/null; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  source "$HOME/.cargo/env"
fi
rustup default stable
rustc --version
cargo --version

echo "== Installing Node tooling hint =="
echo "Install Node via your chosen policy: nvm, fnm, asdf, or distro package. Keep version pinned in repo docs."

echo "== Creating project directory =="
mkdir -p "$HOME/projects/tjarvis"

echo "Bootstrap complete."
