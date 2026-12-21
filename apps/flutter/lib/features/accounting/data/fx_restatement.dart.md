# File companion: fx_restatement.dart

**Exact source:** [apps/flutter/lib/features/accounting/data/fx_restatement.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/data/fx_restatement.dart)

**Git blob:** `9f4a5a6e0b129c9cc200db42253a046c1b7815e4` · 9630 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Keep response count separate from committed revaluation

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `9f4a5a6e0b129c9cc200db42253a046c1b7815e4`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting client and Ledger Services

**Typed input and preconditions:** Scope, original operation ID, valuation cut and owner receipt; pinned response decodes count, journal ID and exact gains/losses.

**Required result:** Return Committed, Unknown or Rejected without implying cash was moved

**Failure/no-effect boundary:** Positive count or value without receipt cannot qualify and never permits new ID

**Acceptance cases (NotRun):**

- B107-23-A: Qualified receipt marks committed restatement only
- B107-23-B: Positive count and no ID remain Unknown; resolve exact original ID


## Implementation upgrade

The pinned ForeignDocument decoder currently does not pass outstanding amounts to the constructor, so its historical fallback uses gross units and carried amount. Keep that fallback only as an explicitly unqualified compatibility view; a restatement request must use the exact owner-supplied outstanding amount, including qualified zero, and retain separate sign for bills. Missing outstanding evidence must not revalue gross exposure.

## Proposed acceptance (NotRun)

Decode a gross foreign bill with units 100 and carried 80 plus authorized outstanding units 25 and carried 20. Under closing rate 0.9, assert request amounts are -25 and -20 and modeled change -2.5, not gross-based -10. Decode fully settled outstanding zero and exclude it from the eligible exposure; omit the fields and assert the legacy view can display gross values without enabling a restatement.
