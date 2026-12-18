# File companion: observability.yml

**Exact source:** [.github/workflows/observability.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/observability.yml)

**Git blob:** `96afb5d2f0d160e323170f080df7aea1a3649e1c` · 1284 bytes · mode `100644`

**Profile and scope:** CI/workflow. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Conditionally parses selected config files and dashboard JSON; workflow path filters differ between push and PR.

**Per-file requirement:** Separate file and parser coverage from service-readiness; determine actual eligibility from exact trigger path and require independent native validation and test signals for deployment proof.

**Acceptance (NotRun):** A root-only change not eligible on a monitored PR does not count as a successful run.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](WORKFLOWS-DESIGN.md).
