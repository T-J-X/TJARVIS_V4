# Ubuntu 26.04 Clean Reset — TJARVIS Development Server

## Purpose

Clean the current Ubuntu server so TJARVIS starts from a controlled baseline.

This is for the development server only.

## Known environment

- Ubuntu Server 26.04
- SSH over Tailscale
- i9 12th gen class CPU
- 32 GB RAM
- 2 TB storage
- Docker currently running

## Non-negotiable safety rules

Do not remove:

- Tailscale
- SSH access
- user home directory
- unknown mounted disks
- backups

Do not run destructive scripts without reading them.

## Script order

```bash
cd ops/ubuntu-26.04-clean-reset/scripts
bash 01-audit-server.sh
TJARVIS_CONFIRM_CLEAN=YES bash 02-clean-project-runtime.sh
bash 03-bootstrap-dev-deps.sh
```

## What cleanup removes

- old TJARVIS containers
- old Docker containers/images/volumes if confirmed
- old local Rust bot daemon/systemd services if named TJARVIS-like
- old project runtime directories if confirmed

## What cleanup does not remove by default

- Tailscale
- SSH
- Docker Engine package itself
- user account
- production secrets unless manually deleted

## Optional Docker Engine reinstall

If Docker itself is broken, reinstall it separately using Docker’s official Ubuntu instructions.

## v0.4 Cleanup Modes

There are now two cleanup modes:

```txt
02-clean-tjarvis-only.sh
  Safe cleanup for TJARVIS-labelled/named resources only.

03-total-dev-server-reset.sh
  Dangerous total Docker reset for a disposable dev server.
```

Use total reset only if the machine is intentionally being cleared for TJARVIS and no other Docker workloads matter.

Neither script intentionally removes SSH or Tailscale.
