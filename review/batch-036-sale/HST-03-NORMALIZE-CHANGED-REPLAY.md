# HST-03-NORMALIZE-CHANGED-REPLAY

**Status:** Proposed / NotRun. **Stage owner:** Accounting-facing orchestrator. This is a logical interface obligation, not a claim that a Rust type or route exists.

## Explicit inputs

BookRef, OperationRef, effective cut, Quantity/Unit, Money, policy edition, payload digest. Use the shared immutable source, scope and intent references described in [the sale handoff](../BATCH-036-HUSTLE-SALE-HANDOFF.md).

## Stage contract

Validate exact carrier, source revisions, time and canonical identity. Proposal alone never posts.

## Scenario and required outcome

Original CASH intent committed; reuse intent ID with four units instead of three.

Stage outcome: Quantity changes digest, causing conflict.

Whole-slice reference: Conflict; original stock seven and revenue 12 unchanged; new content not synced.

Independently witness the required owner state before and after; retain exact Book, intent, currency/unit, version and receipt/cut. No real account, money movement, publication or device run is authorized by this design.
