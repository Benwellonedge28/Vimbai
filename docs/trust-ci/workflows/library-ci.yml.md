# File companion: library-ci.yml

**Exact source:** [.github/workflows/library-ci.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/library-ci.yml)

**Git blob:** `9557cf5f6560d355cb7c1198d3c6c91735ff92e8` · 2665 bytes · mode `100644`

**Profile and scope:** CI/workflow. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Runs safety/format/lint and exports built local/sync binaries and a Postgres endpoint to workspace tests.

**Per-file requirement:** Require run evidence for actual binary-backed and Postgres-specific cases on the same tested commit; retain complete history and existing validations.

**Acceptance (NotRun):** Missing endpoint results in skipped test, which cannot qualify a Postgres-dependent release.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](WORKFLOWS-DESIGN.md).


## Batch 117 implementation handoff

Workspace test success remains useful regression evidence but must not be interpreted as proof of exact required cases, backend/profile execution or release admission. Bind case receipts to the build digest. [Cutover implementation handoff](../../../review/BATCH-117-IMPLEMENTATION-HANDOFF.md).
