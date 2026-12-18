# File companion: exchange_differences.dart

**Exact source:** [apps/flutter/lib/features/accounting/data/exchange_differences.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/data/exchange_differences.dart)

**Git blob:** `437e4583ed86abe93cd589c640f13d26a30e2045` · 6116 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Qualify settled and held difference independently

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `437e4583ed86abe93cd589c640f13d26a30e2045`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting projection

**Typed input and preconditions:** Cut, currency, exact difference and settlement owner receipt; pinned has settled bool and separate report amounts.

**Required result:** Use Held or SettledWithReceipt or Unknown and retain original values in compatibility output

**Failure/no-effect boundary:** settled=true without receipt cannot certify completed settlement or change ledger

**Acceptance cases (NotRun):**

- B107-22-A: Verified settlement goes to qualified settled bucket once
- B107-22-B: Legacy bool without receipt remains Unknown for protected read
