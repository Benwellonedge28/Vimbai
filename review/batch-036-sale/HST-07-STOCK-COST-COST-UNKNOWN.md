# HST-07-STOCK-COST-COST-UNKNOWN

**Status:** Proposed / NotRun. **Stage owner:** Inventory and Costing. This is a logical interface obligation, not a claim that a Rust type or route exists.

## Explicit inputs

Stock cut, expected position revision, exact quantity/unit and recognized method basis. Use the shared immutable source, scope and intent references described in [the sale handoff](../BATCH-036-HUSTLE-SALE-HANDOFF.md).

## Stage contract

Verify scope, eligible quantity and exact cost, Inventory owns linked staging, no competing writer. Unqualified stock or cost holds aggregate sale.

## Scenario and required outcome

Same cash draft and sufficient stock, but no qualified cost revision at the sale cut.

Stage outcome: Missing basis prevents recognition or move in this slice.

Whole-slice reference: Keep private pending. Do not certify completed sale for this narrow slice or infer zero cost, movement or profit.

Independently witness the required owner state before and after; retain exact Book, intent, currency/unit, version and receipt/cut. No real account, money movement, publication or device run is authorized by this design.
