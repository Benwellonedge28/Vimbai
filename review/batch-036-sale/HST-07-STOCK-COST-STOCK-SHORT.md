# HST-07-STOCK-COST-STOCK-SHORT

**Status:** Proposed / NotRun. **Stage owner:** Inventory and Costing. This is a logical interface obligation, not a claim that a Rust type or route exists.

## Explicit inputs

Stock cut, expected position revision, exact quantity/unit and recognized method basis. Use the shared immutable source, scope and intent references described in [the sale handoff](../BATCH-036-HUSTLE-SALE-HANDOFF.md).

## Stage contract

Verify scope, eligible quantity and exact cost, Inventory owns linked staging, no competing writer. Unqualified stock or cost holds aggregate sale.

## Scenario and required outcome

Three units requested, only two available and no negative-stock/backorder policy.

Stage outcome: Only two available; stock unchanged.

Whole-slice reference: Stock refusal; preserve unmatched tender evidence if present. Stock two, no new sales or accounting effect.

Independently witness the required owner state before and after; retain exact Book, intent, currency/unit, version and receipt/cut. No real account, money movement, publication or device run is authorized by this design.
