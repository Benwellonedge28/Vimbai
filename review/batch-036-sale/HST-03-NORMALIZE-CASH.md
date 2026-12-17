# HST-03-NORMALIZE-CASH

**Status:** Proposed / NotRun. **Stage owner:** Accounting-facing orchestrator. This is a logical interface obligation, not a claim that a Rust type or route exists.

## Explicit inputs

BookRef, OperationRef, effective cut, Quantity/Unit, Money, policy edition, payload digest. Use the shared immutable source, scope and intent references described in [the sale handoff](../BATCH-036-HUSTLE-SALE-HANDOFF.md).

## Stage contract

Validate exact carrier, source revisions, time and canonical identity. Proposal alone never posts.

## Scenario and required outcome

Synthetic sale three units at 4 USD, exact cost 2 USD per unit, ten initially available, cash observed 12 USD.

Stage outcome: Total 12 USD, quantity three, synthetic no-tax policy.

Whole-slice reference: After matching owner receipts: revenue 12, COGS 6, gross profit 6, cash observation 12, AR zero, stock seven.

Independently witness the required owner state before and after; retain exact Book, intent, currency/unit, version and receipt/cut. No real account, money movement, publication or device run is authorized by this design.
