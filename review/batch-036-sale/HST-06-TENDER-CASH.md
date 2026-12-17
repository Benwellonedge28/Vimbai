# HST-06-TENDER-CASH

**Status:** Proposed / NotRun. **Stage owner:** Payments observes; Receivables owns qualified credit. This is a logical interface obligation, not a claim that a Rust type or route exists.

## Explicit inputs

Exact due Money, cash/provided observation refs, customer, explicit terms. Use the shared immutable source, scope and intent references described in [the sale handoff](../BATCH-036-HUSTLE-SALE-HANDOFF.md).

## Stage contract

Funding must match qualified observation and approved credit, with no initiation of payment. Missing funding stays unresolved.

## Scenario and required outcome

Synthetic sale three units at 4 USD, exact cost 2 USD per unit, ten initially available, cash observed 12 USD.

Stage outcome: Observe 12 USD cash in authorized source.

Whole-slice reference: After matching owner receipts: revenue 12, COGS 6, gross profit 6, cash observation 12, AR zero, stock seven.

Independently witness the required owner state before and after; retain exact Book, intent, currency/unit, version and receipt/cut. No real account, money movement, publication or device run is authorized by this design.
