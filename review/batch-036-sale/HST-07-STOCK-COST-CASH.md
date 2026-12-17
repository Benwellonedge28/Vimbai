# HST-07-STOCK-COST-CASH

**Status:** Proposed / NotRun. **Stage owner:** Inventory and Costing. This is a logical interface obligation, not a claim that a Rust type or route exists.

## Explicit inputs

Stock cut, expected position revision, exact quantity/unit and recognized method basis. Use the shared immutable source, scope and intent references described in [the sale handoff](../BATCH-036-HUSTLE-SALE-HANDOFF.md).

## Stage contract

Verify scope, eligible quantity and exact cost, Inventory owns linked staging, no competing writer. Unqualified stock or cost holds aggregate sale.

## Scenario and required outcome

Synthetic sale three units at 4 USD, exact cost 2 USD per unit, ten initially available, cash observed 12 USD.

Stage outcome: Ten available minus three, COGS 6 USD if owners confirm.

Whole-slice reference: After matching owner receipts: revenue 12, COGS 6, gross profit 6, cash observation 12, AR zero, stock seven.

Independently witness the required owner state before and after; retain exact Book, intent, currency/unit, version and receipt/cut. No real account, money movement, publication or device run is authorized by this design.
