# HST-03-NORMALIZE-PARTIAL-CREDIT

**Status:** Proposed / NotRun. **Stage owner:** Accounting-facing orchestrator. This is a logical interface obligation, not a claim that a Rust type or route exists.

## Explicit inputs

BookRef, OperationRef, effective cut, Quantity/Unit, Money, policy edition, payload digest. Use the shared immutable source, scope and intent references described in [the sale handoff](../BATCH-036-HUSTLE-SALE-HANDOFF.md).

## Stage contract

Validate exact carrier, source revisions, time and canonical identity. Proposal alone never posts.

## Scenario and required outcome

Same sale; observe cash 5 USD, explicitly approve 7 USD balance for exact named customer with qualified terms.

Stage outcome: Bind exactly 5 observed plus approved 7 credit to total 12.

Whole-slice reference: After verified receipts: revenue 12, cost 6, cash 5, AR 7, stock seven.

Independently witness the required owner state before and after; retain exact Book, intent, currency/unit, version and receipt/cut. No real account, money movement, publication or device run is authorized by this design.
