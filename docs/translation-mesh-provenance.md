# TJARVIS V4 Translation Mesh provenance

[The existing copyright notice](../LICENSE.md) reserves all rights in the
original Translation Mesh code and documentation that TJX created and owns.

- **5 July 2026.** The [Module 08 specification](https://github.com/T-J-X/TJARVIS_V4/blob/cee85cd134cc89ff23e4826224ec5da349ee0f97/modules/08-translations-and-language-mesh.md)
  documented the design for Translations and Language Mesh. GitHub attributes
  that unsigned commit to `T-J-X`. The record alone cannot establish sole
  authorship of the design.
- **27 December 2026.** GitHub lists `T-J-X` as the author of
  [commit `d8e124821e`](https://github.com/T-J-X/TJARVIS_V4/commit/d8e124821e97c77b0aa177726acd47f159b6f056)
  and verifies its signature. That change introduced the Rust
  [`plan_mesh_create` function](https://github.com/T-J-X/TJARVIS_V4/blob/d8e124821e97c77b0aa177726acd47f159b6f056/crates/modules/src/translations.rs#L175-L265)
  and [routing tests](https://github.com/T-J-X/TJARVIS_V4/blob/d8e124821e97c77b0aa177726acd47f159b6f056/apps/bot/tests/fixtures/mesh_create.rs#L153-L220).
  The planner checks guild and mesh membership, excludes the source channel
  and rejects messages already recorded as translated copies.

This note makes no claim to the idea of graph routing or to Discord functionality.
Third-party code and dependencies retain their own terms. Prior licenses,
GitHub’s terms and rights under applicable law remain unchanged. This note
grants no license and creates no customer agreement.
