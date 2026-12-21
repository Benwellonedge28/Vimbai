# File companion: invoicing_service.dart

**Exact source:** [apps/flutter/lib/features/invoicing/data/invoicing_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/invoicing/data/invoicing_service.dart)

**Git blob:** `428df54fd9a41fcfdc1a711d7091b68831454801` · 31436 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

recordPayment checks a local outstanding amount before POST; that snapshot is not authoritative across concurrent payments. Require positive exact inputs, a current invoice identity and an independently returned allocation receipt before treating the amount as applied.

## Proposed acceptance (NotRun)

For an invoice shown as USD40 outstanding, request USD30 while a concurrent USD20 is allocated. The owner refuses the stale request and outstanding remains USD20; the UI must not reduce it below zero. Negative USD1 must cause no POST.
