# 003 — Manuals in a separate repo, gated by GitHub PR review

## Status

Accepted

## Context

In the paper era, manual revisions were emailed as attachments and edited
ad hoc — no review, no history, no enforced approval. Manual content (step text,
photos, safety notes) changes far more often than application code and is edited
by ops/quality staff, not engineers. Coupling manuals to the application repo
would force a code deploy for every wording fix and mix two very different review
audiences. Manual accuracy is also a safety and IP concern, so changes need a
real approval gate and a full audit trail.

## Decision

Manual content lives in a **separate GitHub repository**, `kitting-manuals`
(org `atsume-group`), and every change goes through a pull request:

- **PR review is the approval gate.** Branch protection on `main` requires a PR,
  **2 approving reviews**, code-owner review (`CODEOWNERS` → ops lead + quality
  lead), passing status checks, and dismissal of stale approvals on new commits.
  Direct pushes to `main` are disallowed, admins included.
- **Webhook reload.** On merge to `main`, a GitHub `push` webhook POSTs to
  `/webhook/manual-reload`. The app verifies `X-Hub-Signature-256` (HMAC-SHA256
  over the raw body using `WEBHOOK_SECRET`), then `git pull --rebase`, re-parses
  `manifest.toml`, and upserts the new git tag into `manual_versions`. No app
  redeploy is needed; content is live within minutes.
- **CI lint** (`manifest-lint`) validates TOML syntax, contiguous `1..N` step
  numbering, and image-reference integrity before a human reviews.

## Consequences

- Every manual revision has an immutable trail: PR, commits, approvers,
  timestamps, merge SHA — auditable at zero extra cost.
- The 2-person code-owner approval is enforced mechanically; it cannot be skipped.
- Manual updates decouple from the code deploy cycle; ops can revise content
  without engineering involvement.
- IP control: manual content permissions are managed by the GitHub org,
  separately from application source.
- Cost: a second repository to administer, and the app now has a runtime
  dependency on reaching GitHub at startup (mitigated — see ADR 005 and the
  runbook's "manuals repo unreachable" procedure).
