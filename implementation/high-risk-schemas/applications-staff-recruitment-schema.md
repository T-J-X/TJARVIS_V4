# Applications & Staff Recruitment — Deep Schema and Workflow

## Data Classification

- form config: internal_config
- applicant answers: sensitive_user_content / personal_data
- reviewer notes: moderation_sensitive
- role grants: operational_metadata

## Tables

```sql
CREATE TABLE application_forms (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  name TEXT NOT NULL,
  status TEXT NOT NULL CHECK (status IN ('draft','live','archived')),
  trigger_type TEXT NOT NULL CHECK (trigger_type IN ('slash','button','reaction','dashboard')),
  review_channel_id TEXT,
  accepted_role_id TEXT,
  cooldown_seconds INTEGER NOT NULL DEFAULT 0,
  config JSONB NOT NULL DEFAULT '{}'::jsonb,
  created_by_user_id TEXT NOT NULL,
  updated_by_user_id TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE application_form_fields (
  id UUID PRIMARY KEY,
  form_id UUID NOT NULL REFERENCES application_forms(id) ON DELETE CASCADE,
  position INTEGER NOT NULL,
  field_type TEXT NOT NULL CHECK (field_type IN ('short_text','long_text','multiple_choice','yes_no')),
  label TEXT NOT NULL,
  required BOOLEAN NOT NULL DEFAULT true,
  options JSONB NOT NULL DEFAULT '[]'::jsonb,
  UNIQUE (form_id, position)
);

CREATE TABLE application_submissions (
  id UUID PRIMARY KEY,
  guild_id TEXT NOT NULL,
  form_id UUID NOT NULL REFERENCES application_forms(id),
  applicant_user_id TEXT NOT NULL,
  status TEXT NOT NULL CHECK (status IN ('pending','under_review','accepted','denied','waitlisted','more_info_requested','withdrawn')),
  answers JSONB NOT NULL,
  reviewer_user_id TEXT,
  decision_message TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_application_submissions_guild_status ON application_submissions (guild_id, status, created_at DESC);
```

## Workflow

1. Admin builds form in dashboard.
2. Form is previewed as Discord modal/panel.
3. Applicant submits via interaction.
4. Submission posted to private review channel.
5. Reviewer accepts/denies/waitlists/requests info.
6. Role grant occurs only after role hierarchy check.
7. Applicant receives DM if allowed and configured.
