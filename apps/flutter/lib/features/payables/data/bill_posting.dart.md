# File companion: bill_posting.dart

**Exact source:** [apps/flutter/lib/features/payables/data/bill_posting.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/payables/data/bill_posting.dart)

**Git blob:** `3656fe49bcebc7f9842e036644b87af0c7895ac8` · 7920 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

The pure billPosting helper proposes balanced sides from the chart and source tax, not actual journal state. Qualified tax requires a reclaim account and is not absorbed into cost when unavailable.

## Proposed acceptance (NotRun)

Propose gross USD100 and approved reclaimable tax USD12 against a valid chart: expect debit cost USD88 and debit tax USD12 against credit payable USD100. Remove the reclaim account and expect refusal with no proposed sides or journal operation.
