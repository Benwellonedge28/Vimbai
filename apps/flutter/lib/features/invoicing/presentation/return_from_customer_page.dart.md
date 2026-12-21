# File companion: return_from_customer_page.dart

**Exact source:** [apps/flutter/lib/features/invoicing/presentation/return_from_customer_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/invoicing/presentation/return_from_customer_page.dart)

**Git blob:** `01f0d600e2e20f625b2367310008d8f35945e56b` · 17223 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Changing customer already clears the selected original invoice in the page. Require a fresh matching selection and freeze the selected original invoice, customer and amount throughout an in-flight request; a financial credit does not create cash or stock receipts.

## Proposed acceptance (NotRun)

Select C1/I9 and then change to C2. Submit a linked return without a fresh C2 invoice and assert no post. For a fresh matched return with valid owner journal evidence, show a credit and no money-out confirmation; a late C1 response cannot be rendered under C2.
