# File companion: documentation-import.yml

**Exact source:** [.github/workflows/documentation-import.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/documentation-import.yml)

**Git blob:** `baa8fc3d4a9ae3aa23d4bd7eb001a94b8a9e92b5` · 2584 bytes · mode `100644`

**Profile and scope:** CI/workflow. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Manual import accepts a JSON map of Markdown paths under docs, and branch/PR creation follows nonempty changes.

**Per-file requirement:** Preserve no-op for identical content and manual authorizations. Before publication require verified all-path scope, exact staged-diff digest and approval for that change set.

**Acceptance (NotRun):** This design authorizes no invocation; same-byte approved subset stays no-op, and out-of-scope entries cause no publication.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](WORKFLOWS-DESIGN.md).


## Batch 117 implementation handoff

Import or link checks establish document integration, not equivalent clauses or preservation of uncopied original requirements. Mark these evidence classes separately. [Cutover implementation handoff](../../../review/BATCH-117-IMPLEMENTATION-HANDOFF.md).
