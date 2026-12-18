# HST-03-NORMALIZE-COST-UNKNOWN

**Status:** Proposed / NotRun. **Stage owner:** Accounting-facing orchestrator. This is a logical interface obligation, not a claim that a Rust type or route exists.

## Explicit inputs

BookRef, OperationRef, effective cut, Quantity/Unit, Money, policy edition, payload digest. Use the shared immutable source, scope and intent references described in [the sale handoff](../BATCH-036-HUSTLE-SALE-HANDOFF.md).

## Stage contract

Validate exact carrier, source revisions, time and canonical identity. Proposal alone never posts.

## Scenario and required outcome

Same cash draft and sufficient stock, but no qualified cost revision at the sale cut.

Stage outcome: Represent cost as absent, not zero.

Whole-slice reference: Keep private pending. Do not certify completed sale for this narrow slice or infer zero cost, movement or profit.

Independently witness the required owner state before and after; retain exact Book, intent, currency/unit, version and receipt/cut. No real account, money movement, publication or device run is authorized by this design.
