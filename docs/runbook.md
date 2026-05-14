# Operations Runbook — Atsume THE HELP / Kitting OS

Target: on-call engineer. Fly app: **`atsm-help`**, primary region **`nrt`** (Tokyo).
All commands assume `flyctl` is authenticated (`fly auth login`) and you are in
the `kitting-system/` directory (where `fly.toml` lives).

## Health endpoints

| Endpoint | Meaning | Fly behaviour on failure |
|---|---|---|
| `GET /healthz` | **Liveness** — process is up and the event loop responds. Does not touch the DB. | Fly restarts the machine. |
| `GET /readyz` | **Readiness** — DB pool reachable and manual content loaded into memory. | Fly stops routing traffic to the machine until it passes again. |

A machine that is live but not ready is usually starting up (cloning manuals,
warming the pool) or has lost its DB connection.

## Deploy

```bash
# From kitting-system/ — builds the Dockerfile, pushes, and rolls out.
fly deploy

# Watch the rollout.
fly status
fly releases            # confirm the new version is "complete"
```

CI (`.github/workflows/deploy.yml`) runs `fly deploy` automatically on merge to
`main` after the QA gates pass. Manual `fly deploy` is for hotfixes only.

## Roll back

```bash
# List releases, newest first. Note the image ref of the last good release.
fly releases

# Re-deploy a known-good image directly (fastest path).
fly deploy --image registry.fly.io/atsm-help:<previous-tag>

# Confirm.
fly status
curl -fsS https://atsm-help.fly.dev/readyz
```

If the bad release was a migration, see "DB down" below — never roll the schema
back blindly; migrations are forward-only.

## Logs

```bash
fly logs                       # live tail (JSON lines from `tracing`)
fly logs --no-tail | tail -500 # recent history
```

Logs are structured JSON. Every request carries a `request_id` — grep on it to
follow one request end to end. PINs and device keys are never logged.

## Secrets — set and rotate

Secrets are injected per environment and never committed. Set or rotate:

```bash
fly secrets set COOKIE_KEY="$(openssl rand -base64 64)"
fly secrets set PIN_PEPPER="$(openssl rand -base64 32)"
fly secrets set WEBHOOK_SECRET="$(openssl rand -hex 32)"
fly secrets set INITIAL_TENANT_PIN=<value-from-ops>
fly secrets set DATABASE_URL="postgres://..."

fly secrets list               # shows names + digests, never values
```

Setting a secret triggers a rolling restart. **Rotating `WEBHOOK_SECRET`**: update
the GitHub webhook secret in the `kitting-manuals` repo settings *first*, then
`fly secrets set` — otherwise webhook deliveries 401 in the gap.
**Rotating `COOKIE_KEY`** invalidates all active sessions (users must re-enter the
PIN); do it during a quiet window.

## Incident response

### DB down

Symptoms: `/readyz` red, `fly logs` shows SQLx pool / connection errors.

1. `fly postgres list` then `fly status -a <pg-app>` — is the Postgres app healthy?
2. `fly checks list -a <pg-app>` for the cause.
3. If the Postgres app is down: `fly machine restart -a <pg-app> <machine-id>`.
4. Phase 0 (manual viewing) only needs the pool at startup; if the DB recovers,
   the app's pool reconnects automatically — no app restart needed.
5. If a bad migration is suspected, do **not** roll the schema back. Restore the
   Postgres app from its latest snapshot (`fly postgres ...` snapshot restore) and
   re-deploy the matching app image.

### Manuals repo unreachable at startup

Symptoms: app starts but `/readyz` stays red; logs show git clone/auth failure
against `MANUAL_GIT_URL`.

1. Confirm GitHub is up and the `kitting-manuals` repo is reachable.
2. Check the clone credential (PAT) used by the app is valid and unexpired.
3. The persistent volume keeps the last good `/data/manuals` checkout — if the
   clone fails but a prior checkout exists, the app should serve stale content.
   If it does not, `fly machine restart` to retry; the volume's copy is used.
4. As a last resort, `fly ssh console` into the machine and `git pull` manually
   inside `/data/manuals`.

### Webhook failures

Symptoms: a merged manual PR is not reflected; GitHub shows failed deliveries.

1. GitHub → `kitting-manuals` repo → Settings → Webhooks → Recent Deliveries.
2. **401** = signature mismatch: the repo's webhook secret and the app's
   `WEBHOOK_SECRET` differ. Re-set both to the same value (see rotation note above).
3. **5xx / timeout** = app-side error: `fly logs`, grep the delivery's
   `request_id`, fix, then use GitHub's "Redeliver" button.
4. Manual fallback: `fly ssh console`, `cd /data/manuals && git pull`, then
   restart the machine to re-parse `manifest.toml`.

### Region outage (nrt / Tokyo)

1. `fly status` — confirm all machines in `nrt` are down.
2. `fly platform status` / Fly status page — confirm it is a regional outage.
3. Scale into a fallback region (`hkg` Hong Kong or `sin` Singapore are the
   nearest options):
   ```bash
   fly scale count 1 --region hkg
   fly status
   ```
4. Managed Postgres failover is handled by Fly at the cluster level — see
   `fly mpg` and the cluster dashboard if the primary region is affected.
5. When `nrt` recovers: `fly scale count 1 --region nrt` and scale the
   temporary fallback machine back down.
