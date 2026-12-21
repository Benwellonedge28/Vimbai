# File companion: banking_models.dart

**Exact source:** [apps/flutter/lib/features/banking/models/banking_models.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/banking/models/banking_models.dart)

**Git blob:** `d2d7f7e09484228849de6d4d16865e8e4f51ea65` · 5418 bytes · mode `100644`

**Profile and scope:** Flutter model. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

BankTransaction currently accepts two aliases for connection/date and falls back to status/timestamp for reconciliation. Owner-qualified parsing must keep legacy aliases but reject conflicting co-present identity/date values; fallback status is compatibility display only, not validation of a matching journal or provider settlement.

## Proposed acceptance (NotRun)

Decode synthetic transaction Tx1 from each alias shape with exact amount 10.000001 and matching connection/date; assert exact equivalent qualified identity. Send both different date aliases in one record and expect conflict. Send reconciled:true without a matching owner receipt and assert no qualified journal match.
