# 005 — Manuals fetched via the `git` CLI behind a `ManualSource` trait

## Status

Accepted

## Context

ADR 003 puts manual content in the `kitting-manuals` repo, cloned at startup and
pulled on webhook. We need a mechanism to fetch and update that checkout. Options
were: (a) embed a Rust git library (e.g. `git2`/libgit2), or (b) shell out to the
`git` CLI. The operations needed are minimal — `clone --depth 1` and
`pull --rebase` — and tests and local development must run without any network
or real repository at all.

## Decision

Define a `ManualSource` trait in the application layer and implement it in
`infrastructure/`:

- **`GitManualSource`** — the production implementation, which shells out to the
  system `git` CLI (`std::process::Command` / tokio `process`) for
  `clone --depth 1` and `pull --rebase` against `MANUAL_GIT_URL`.
- **`LocalDirManualSource`** — a dev/test implementation that simply reads a
  directory on disk (`MANUAL_LOCAL_PATH`), doing no git work at all.

The implementation is selected at startup from `MANUAL_SOURCE` (`git` | `local`).
We do **not** embed a git library.

## Consequences

- Simplicity: no libgit2 build dependency, no large native crate, no FFI surface.
  The code we own is a thin wrapper over two well-understood `git` invocations.
- The runtime cost is already paid: the Alpine-based runtime image ships `git`,
  so there is no extra image weight or install step.
- Tests and local development use `LocalDirManualSource` and need no network, no
  credentials, and no real repo — the sibling `kitting-manuals` checkout (or any
  directory) is enough. This keeps `cargo test` hermetic and fast.
- The trait boundary means the git dependency is swappable; if a library is ever
  warranted, only `infrastructure/` changes.
- Cost: shelling out means parsing process exit codes and stderr instead of typed
  errors, and the runtime image must keep `git` installed. Both are minor and
  contained to the one infrastructure module.
