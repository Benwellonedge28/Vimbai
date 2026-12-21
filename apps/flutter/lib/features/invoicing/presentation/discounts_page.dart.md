# File companion: discounts_page.dart

**Exact source:** [apps/flutter/lib/features/invoicing/presentation/discounts_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/invoicing/presentation/discounts_page.dart)

**Git blob:** `5b52f935e53483246b34be28c2877d84a838a9a8` · 16625 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

The page saves the rule, reloads its table and obtains an illustrative quote for total 1000. Treat saved rule visibility and the illustrative quote as independent: an example failure does not mean a rule save failed, and a successful example is not an invoice price.

## Proposed acceptance (NotRun)

Save R1 successfully and reread it, then refuse the sample quote. Verify R1 remains shown with Example unavailable and there is no second save. Return a sample later and label it with example amount/date, without replacing any recorded invoice.
