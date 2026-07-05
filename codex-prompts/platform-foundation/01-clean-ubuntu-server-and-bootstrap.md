# Codex Prompt — Clean Ubuntu 26.04 Server and Bootstrap TJARVIS Dev Environment

## Goal

Prepare the Ubuntu 26.04 development server for TJARVIS from a clean baseline while preserving SSH/Tailscale access.

## Environment

- Ubuntu Server 26.04
- Access via Tailscale SSH / SSH over Tailscale
- i9 12th gen class CPU
- 32 GB RAM
- 2 TB storage
- Docker currently installed/running

## Read

- `ops/ubuntu-26.04-clean-reset/README.md`
- `ops/ubuntu-26.04-clean-reset/scripts/01-audit-server.sh`
- `ops/ubuntu-26.04-clean-reset/scripts/02-clean-project-runtime.sh`
- `ops/ubuntu-26.04-clean-reset/scripts/03-bootstrap-dev-deps.sh`
- `implementation/10-local-dev-environment.md`
- `implementation/12-secrets-and-env-contract.md`

## Hard safety rules

- Do not remove Tailscale.
- Do not disable SSH.
- Do not delete home directory.
- Do not delete unknown mounted disks.
- Do not run destructive cleanup unless explicitly confirmed.
- Do not expose or print secrets.

## Tasks

1. Audit server state.
2. Stop/remove old TJARVIS/runtime processes if present.
3. Remove old Docker containers/images/volumes only after confirmation.
4. Remove old Rust daemon/systemd services only after confirmation.
5. Install/verify clean development dependencies.
6. Create project directory layout.
7. Produce a final server state report.

## Acceptance criteria

- Tailscale still works.
- SSH still works.
- Docker is clean and usable.
- Rust toolchain is installed/verified.
- No old bot daemon is running.
- No production secrets were touched.
