# File companion: pay_supplier_out_sheet.dart

**Exact source:** [apps/flutter/lib/features/payables/presentation/pay_supplier_out_sheet.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/payables/presentation/pay_supplier_out_sheet.dart)

**Git blob:** `837ebf8e7791d4945a6261e317b14c1a50e163f5` · 15346 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

The pinned page falls back to null if FX bill lookup throws, which conflates unresolved scope with domestic bill; do not admit a domestic cash entry in that case. Keep exact cash evidence separate from the exchange-difference posting so a partial failure cannot replay money-out.

## Proposed acceptance (NotRun)

Open foreign bill VB3 and make the FX lookup unavailable. Assert no cash.record attempted. Retry to find a verified foreign bill, then allow cash receipt but reject FX posting; keep cash evidence and show FX unresolved without repeating the cash write.
