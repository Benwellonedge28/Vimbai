# File companion: sales_return.dart

**Exact source:** [apps/flutter/lib/features/invoicing/data/sales_return.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/invoicing/data/sales_return.dart)

**Git blob:** `85d2e5f683afca00c1da8e6ebee49f153ae9388d` · 5047 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

The invoice-linked recorder receives original invoice number and named taxes. Require both return/invoice references and the same owner-qualified customer and tax basis; a successful return is a credit record, not proof money was refunded.

## Proposed acceptance (NotRun)

Post return R1 for exact USD20 against I8 and customer C1; accept only a matching owner credit receipt. Give an equal USD20 receipt for the user's other invoice or omit the original link and require no qualified credit or cash refund state.
