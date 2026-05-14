# `kitting-manuals` Repository Setup

This guide creates and configures the **`kitting-manuals`** GitHub repository — the
separate repo that holds manual content (step text, photos, safety notes) for the
Kitting OS. The app (`atsm-help`) clones it at startup and hot-reloads it via a
GitHub webhook. Keeping manuals out of the application repo decouples manual
revisions from code deploys and lets a PR review act as the 2-person approval gate.

See ADR [`003-github-pr-for-manuals.md`](decisions/003-github-pr-for-manuals.md)
and [`005-manuals-via-git-cli.md`](decisions/005-manuals-via-git-cli.md).

## 1. Create the repository

- Org: `atsume-group`
- Name: `kitting-manuals`
- Visibility: private
- Do not add a license/README from the GitHub UI — the repo content is created
  from the prepared tree.

## 2. Repository structure

```
kitting-manuals/
├── README.md
├── kits/
│   └── kit-a1/
│       ├── manifest.toml          # KIT-A1 spec + all 28 steps
│       ├── docs/safety.md         # safety notes for KIT-A1
│       └── images/                # photos, referenced by manifest.toml
└── .github/
    ├── CODEOWNERS
    ├── PULL_REQUEST_TEMPLATE.md
    └── workflows/
        └── manifest-lint.yml      # CI: TOML valid, steps 1..N contiguous, images exist
```

Each kit is a directory under `kits/`. Adding a new kit = a new `kits/<kit-id>/`
directory with its own `manifest.toml`.

## 3. CODEOWNERS

`.github/CODEOWNERS`:

```
kits/*  @atsume-group/ops-lead  @atsume-group/quality-lead
```

This forces every change under `kits/` to be reviewed by both the ops lead and
the quality lead. Create those two GitHub teams in the `atsume-group` org and
populate them with real users before relying on the gate.

## 4. Branch protection (`main`)

Settings → Branches → Add rule, pattern `main`:

- **Require a pull request before merging** — enabled.
- **Require approvals** — `2`.
- **Require review from Code Owners** — enabled.
- **Dismiss stale pull request approvals when new commits are pushed** — enabled.
- **Require status checks to pass before merging** — enabled; select the
  `manifest-lint` check.
- **Do not allow bypassing the above settings** — enabled (applies to admins too).
- **Restrict who can push to matching branches** — no one; all changes go through PRs.

## 5. Webhook

Settings → Webhooks → Add webhook:

| Field | Value |
|---|---|
| Payload URL | `https://<app>/webhook/manual-reload` (production: `https://atsm-help.fly.dev/webhook/manual-reload`) |
| Content type | `application/json` |
| Secret | the value of the app's `WEBHOOK_SECRET` (same string on both sides) |
| SSL verification | enabled |
| Events | "Just the `push` event" |
| Active | yes |

On push to `main` GitHub POSTs to the app. The app verifies the
`X-Hub-Signature-256` header with HMAC-SHA256 over the raw body using
`WEBHOOK_SECRET`; a mismatch is rejected with `401`. On success the app runs
`git pull --rebase`, re-parses `manifest.toml`, and upserts the new git tag into
`manual_versions`. Rotation procedure: see `runbook.md` → "Secrets".

## 6. How `manifest.toml` maps to the app's domain model

`manifest.toml` is the on-disk source of truth; the app parses it into the
`domain` value objects. The mapping is 1:1:

| `manifest.toml` | App domain type | Notes |
|---|---|---|
| `[kit].id` | `KitId` (newtype) | e.g. `"KIT-A1"` |
| `[kit].name` | `Kit.name` | |
| `[kit].manual_ref` | `ManualRef` → `ManualVersion.manual_ref` | a git tag, e.g. `"kit-a1-v1.0"`. The DB stores this tag, not the content. |
| `[kit].public_state` | `ManualVersion.public_state` | `draft` / `published` / `archived` |
| `[[phases]]` | grouping metadata | `slug` ∈ `preparation|assembly|software|inspection`, plus a Japanese `label` |
| `[[steps]]` | `Step` value object | one per row |
| `steps.no` | `Step.no` | `1..28`, contiguous (enforced by `manifest-lint`) |
| `steps.phase` | `Step.phase` | references a `[[phases]].slug` |
| `steps.title` | `Step.title` | |
| `steps.requires_evidence` | `Step.requires_evidence` | `true` for photo/scan steps — drives the Phase 1 poka-yoke evidence requirement |
| `steps.images` | `Step.images` | relative paths under the kit dir; must exist (enforced by CI) |
| `steps.body` | `Step.body` | optional Markdown shown in the Article layout |

What lives **in the database**: `kit_id`, `manual_ref` (the git tag),
`public_state`, `published_at`. What lives **in this repo**: all body text, step
TOML, and image files. The webhook keeps the two in sync.

## 7. CI — `manifest-lint`

`.github/workflows/manifest-lint.yml` runs on every PR and validates each
`kits/*/manifest.toml`:

1. The TOML parses.
2. Step `no` values are exactly `1..N` with no gaps or duplicates.
3. Every path listed in any `steps.images` array exists in the repo.

This is the status check required by branch protection (step 4), so mechanical
errors are caught before a human reviews the PR.
