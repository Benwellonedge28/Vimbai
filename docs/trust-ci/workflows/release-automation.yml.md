# File companion: release-automation.yml

**Exact source:** [.github/workflows/release-automation.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/release-automation.yml)

**Git blob:** `301ea02579807803a4e8bc0109c621d9a6370e98` · 684 bytes · mode `100644`

**Profile and scope:** CI/workflow. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Matches version tags and generates release notes, while the changelog step is not mandatory.

**Per-file requirement:** Separate generated notes from approved tested artifact; verify exact tag and artifact digest against required executed evidence before calling the release qualified.

**Acceptance (NotRun):** Tag points at candidate B but test receipts cover candidate A: no qualified release status regardless of notes.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](WORKFLOWS-DESIGN.md).
