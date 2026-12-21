# File companion: sales_return_posting.dart

**Exact source:** [apps/flutter/lib/features/invoicing/data/sales_return_posting.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/invoicing/data/sales_return_posting.dart)

**Git blob:** `76432a90d86832012e0a7795c0e1ff8189a62f83` · 5071 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

This manual-amount path supplies original invoice reference and an optional exact tax amount rather than a list of tax names. Preserve that distinction; a missing optional field cannot prove a verified tax treatment or authorize allocation to another invoice.

## Proposed acceptance (NotRun)

Submit exact return gross USD12.000001 and explicit owner-qualified tax USD0.000001 against I9; verify unchanged amount strings and receipt references. An acknowledgment with another original invoice cannot qualify even when net and gross amounts agree.
