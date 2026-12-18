# HST-07-STOCK-COST-REVOKED

**Status:** Proposed / NotRun. **Stage owner:** Inventory and Costing. This is a logical interface obligation, not a claim that a Rust type or route exists.

## Explicit inputs

Stock cut, expected position revision, exact quantity/unit and recognized method basis. Use the shared immutable source, scope and intent references described in [the sale handoff](../BATCH-036-HUSTLE-SALE-HANDOFF.md).

## Stage contract

Verify scope, eligible quantity and exact cost, Inventory owns linked staging, no competing writer. Unqualified stock or cost holds aggregate sale.

## Scenario and required outcome

Original cash draft authorized locally; operator's protected sale action revoked before reconnect.

Stage outcome: Revoked effect or stale revision refuses movement.

Whole-slice reference: Keep permitted restricted draft; current authority refuses new effects. No fallback Book or automatic fresh request.

Independently witness the required owner state before and after; retain exact Book, intent, currency/unit, version and receipt/cut. No real account, money movement, publication or device run is authorized by this design.
