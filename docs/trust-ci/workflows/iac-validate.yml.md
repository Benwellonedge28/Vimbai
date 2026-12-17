# File companion: iac-validate.yml

**Exact source:** [.github/workflows/iac-validate.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/iac-validate.yml)

**Git blob:** `0df40127d5d691f16be1d3398c134ee246da8646` · 1201 bytes · mode `100644`

**Profile and scope:** CI/workflow. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Renders base and globbed overlays using Kustomize and validates base Compose plus combinations of base with dev/test/observability.

**Per-file requirement:** Preserve existing static validation; record the complete named variant matrix and explicit missing/skipped states, not only a single successful render.

**Acceptance (NotRun):** One expected overlay is absent: qualified variant evidence remains incomplete even if all discovered overlays pass.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](WORKFLOWS-DESIGN.md).
