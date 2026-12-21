# File companion: raise_with_discount_test.dart

**Exact source:** [apps/flutter/test/features/invoicing/raise_with_discount_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/invoicing/raise_with_discount_test.dart)

**Git blob:** `218bdaf9d7b63dbc2628fb4d74445320b9211ea1` · 6193 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Preserve automatic-versus-selected rule provenance when recalculating on a changed form; the same explicit discount must not be represented both as rule output and as user-entered fixed amount.

## Proposed acceptance (NotRun)

After the source-tested Loyalty selection sends discount_rules, switch to fixed 100 and revise the subtotal; assert one exact discount_amount and no stale rule array, then switch back and confirm the fixed field is absent.
