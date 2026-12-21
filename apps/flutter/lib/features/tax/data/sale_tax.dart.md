# File companion: sale_tax.dart

**Exact source:** [apps/flutter/lib/features/tax/data/sale_tax.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/tax/data/sale_tax.dart)

**Git blob:** `45e220d294c3fc1c71161d3bf62e32c316450914` · 7258 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Tax split keeps exact gross amount, tax and residual distinct; journal lines are a proposal and cannot imply tax remittance.

## Proposed acceptance (NotRun)

Build synthetic gross 1.005001 and tax 0.005000, assert 1.000001 revenue and proposed lines reconcile exactly with no owner effect.
