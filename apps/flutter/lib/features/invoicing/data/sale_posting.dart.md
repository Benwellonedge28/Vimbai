# File companion: sale_posting.dart

**Exact source:** [apps/flutter/lib/features/invoicing/data/sale_posting.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/invoicing/data/sale_posting.dart)

**Git blob:** `84140bb4c94d7475542cdd838e66307cfa4df93a` · 5015 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep engine tax-name selections, exact gross and invoice/customer identifiers attached to the request. A 2xx payload missing journal identity is not evidence of financial posting, and cannot be recovered by posting again under a new number.

## Proposed acceptance (NotRun)

Post invoice I42 for exact USD100.000001 and one approved tax name; assert the outgoing exact amount and name remain intact. The response with matching total but blank journal_entry_id remains unresolved; querying original I42 may show a matching receipt without creating another sale.
