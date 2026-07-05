# Codex Prompt — Module 26: Music Roadmap Placeholder

## Goal

Do **not** implement music playback at launch.

Module 26 is documented for roadmap visibility only. This task may create a placeholder manifest, docs, and disabled dashboard card/status metadata only.

## Required reading

- `modules/26-music.md`
- `architecture/15-roadmap.md`
- `implementation/15-module-acceptance-checklist.md`
- `implementation/16-codex-agent-operating-model.md`
- `implementation/27-dashboard-frontend-contract.md`

## Branch rule

Create one branch for the roadmap placeholder only.

Suggested branch:

```txt
feature/module-26-music-roadmap-placeholder
```

## Implementation sequence

1. Read and summarise the Music module spec.
2. Create or update a roadmap-only module manifest marked `roadmap`, `disabled`, and `unavailable_at_launch`.
3. Add a disabled dashboard card only.
4. Do not add a configure page beyond read-only roadmap/status metadata if required by the dashboard contract.
5. Do not add runtime handlers.
6. Do not add Discord voice/audio dependencies.
7. Do not add music playback, queue, source resolution, DJ role logic, or audio workers.
8. Do not add music API routes except read-only roadmap/status metadata if needed.
9. Add docs explaining roadmap-only status.
10. Add tests confirming Music cannot be enabled at launch.

## Forbidden

- Do not implement playback.
- Do not add Lavalink, FFmpeg, YouTube, Spotify, SoundCloud, audio, voice, or queue dependencies.
- Do not create production runtime jobs for Music.
- Do not enable Music through entitlements, founder access, Pro, Lifetime, or trials.
- Do not modify unrelated modules.
- Do not use production secrets.

## Acceptance criteria

Music appears as a roadmap-only disabled module and cannot be enabled at launch.
