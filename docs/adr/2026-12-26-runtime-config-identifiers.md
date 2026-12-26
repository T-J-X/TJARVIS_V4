# Runtime configuration identifiers

**Proposed. Worker persistence wiring is blocked pending TJX approval.**

The compiler service currently generates `runtime-config-{version}`.
Two guilds can both publish version one. The DB primary key is global
and the version constraint is per guild. Tenant-safe saves reject a
foreign ID rather than reassigning it. The export specifies no replacement
ID format or upgrade policy.

## Options

1. Generate a deterministic identifier from the guild key and version.
   Retries can reproduce the key. The serialized identifier would carry
   tenant information and needs an explicit format and compatibility rule.
2. Allocate an opaque unique identifier once for each publish attempt and
   retain it for replay. This requires deciding who owns that allocation
   and how a retry obtains the same ID.

Choose a format and specify how existing references, rollback and retry
will work before connecting this worker to writes. Existing IDs and the
database schema remain unchanged. No automated conversion is proposed.
