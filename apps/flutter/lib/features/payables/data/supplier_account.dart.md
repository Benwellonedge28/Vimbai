# File companion: supplier_account.dart

**Exact source:** [apps/flutter/lib/features/payables/data/supplier_account.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/payables/data/supplier_account.dart)

**Git blob:** `e700cd45a8ea44fb1a52d88667ad4618ec4ecd67` · 5760 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

SupplierAccount.headline uses legacy lines.isEmpty and balance.isZero convenience checks. A qualified account headline must identify coverage and as-of provenance; zero only qualifies for no balance due with a complete verified scope, not a settlement receipt.

## Proposed acceptance (NotRun)

Render supplier S1 with no line page and confirmed owner balance USD40; do not claim nothing on the account. Return an approved complete USD0 snapshot and say no balance due, without claiming a cash payment occurred.
