# 04 — Auth, Access, and RBAC

## Authority lock

```txt
Discord Owner = full authority
Discord Administrator permission = full authority
TJARVIS Full Admin = same authority if manually granted
Manage Guild alone = no access unless granted manually
```

Role names do not matter. Permissions and explicit TJARVIS access rules matter.

## Dashboard access

Owner/Admin can grant Discord roles access to specific modules/pages.

Examples:

```txt
@R5 -> all modules
@Moderator -> Moderation, Tickets, Reports, Logs
@Event Manager -> Events and Applications
@Billing -> Billing only
```

## Permission levels

- `view`
- `edit`
- `publish`
- `admin`

## Sensitive permissions

Separate explicit gates are required for:

- billing management;
- confession identity reveal;
- cross-server ban sync;
- bot personalizer token workflow;
- analytics/member data export;
- founder/admin grants.
