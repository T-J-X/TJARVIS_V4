# Tickets & Transcripts Implementation Schema

Tickets must not be shallow. It should compete with specialist ticket bots.

## Tables

```sql
CREATE TABLE ticket_panels (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  channel_id TEXT NOT NULL,
  message_id TEXT,
  title TEXT NOT NULL,
  description TEXT,
  embed_json JSONB NOT NULL DEFAULT '{}'::jsonb,
  enabled BOOLEAN NOT NULL DEFAULT true,
  created_by_user_id TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE ticket_forms (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  panel_id UUID REFERENCES ticket_panels(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  enabled BOOLEAN NOT NULL DEFAULT true,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE ticket_form_fields (
  id UUID PRIMARY KEY,
  form_id UUID NOT NULL REFERENCES ticket_forms(id) ON DELETE CASCADE,
  position INTEGER NOT NULL,
  label TEXT NOT NULL,
  field_type TEXT NOT NULL, -- short_text | paragraph | select | checkbox
  required BOOLEAN NOT NULL DEFAULT false,
  options JSONB NOT NULL DEFAULT '[]'::jsonb
);

CREATE TABLE ticket_threads (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  panel_id UUID REFERENCES ticket_panels(id),
  opener_user_id TEXT NOT NULL,
  channel_id TEXT NOT NULL,
  category_id TEXT,
  status TEXT NOT NULL DEFAULT 'open', -- open | claimed | pending | closed | archived
  claimed_by_user_id TEXT,
  priority TEXT NOT NULL DEFAULT 'normal',
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  closed_at TIMESTAMPTZ,
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_ticket_threads_guild_status ON ticket_threads(guild_id, status, created_at DESC);

CREATE TABLE ticket_participants (
  ticket_id UUID NOT NULL REFERENCES ticket_threads(id) ON DELETE CASCADE,
  user_id TEXT NOT NULL,
  role TEXT NOT NULL, -- opener | staff | added_member
  added_by_user_id TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY(ticket_id, user_id)
);

CREATE TABLE ticket_staff_notes (
  id UUID PRIMARY KEY,
  ticket_id UUID NOT NULL REFERENCES ticket_threads(id) ON DELETE CASCADE,
  author_user_id TEXT NOT NULL,
  note TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE ticket_transcripts (
  id UUID PRIMARY KEY,
  ticket_id UUID NOT NULL REFERENCES ticket_threads(id) ON DELETE CASCADE,
  storage_key TEXT NOT NULL,
  format TEXT NOT NULL, -- html | markdown | json
  message_count INTEGER NOT NULL DEFAULT 0,
  generated_by_user_id TEXT,
  generated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

## Workflows

- Open ticket from panel button/modal.
- Optional form before channel/thread creation.
- Staff claim/assign.
- Add/remove participant.
- Private staff notes.
- Close with reason.
- Generate transcript.
- Reopen/archive/delete according to policy.

## Discord preview

Panel builder must preview:

- panel embed
- buttons/selects
- intro message
- close transcript summary

## Idempotency

Ticket creation idempotency key:

```txt
ticket:create:{guild_id}:{panel_id}:{opener_user_id}:{interaction_id}
```
