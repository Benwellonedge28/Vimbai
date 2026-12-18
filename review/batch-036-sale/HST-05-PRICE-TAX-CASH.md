# HST-05-PRICE-TAX-CASH

**Status:** Proposed / NotRun. **Stage owner:** Catalogue and Taxation evidence read by Accounting. This is a logical interface obligation, not a claim that a Rust type or route exists.

## Explicit inputs

ProductRevision, quantity/unit, exact price, tax edition and effective time. Use the shared immutable source, scope and intent references described in [the sale handoff](../BATCH-036-HUSTLE-SALE-HANDOFF.md).

## Stage contract

Keep admitted price and tax basis immutable for the operation. No general legal conclusion or implicit rounding.

## Scenario and required outcome

Synthetic sale three units at 4 USD, exact cost 2 USD per unit, ten initially available, cash observed 12 USD.

Stage outcome: Three at 4 equals 12 USD and synthetic zero tax.

Whole-slice reference: After matching owner receipts: revenue 12, COGS 6, gross profit 6, cash observation 12, AR zero, stock seven.

Independently witness the required owner state before and after; retain exact Book, intent, currency/unit, version and receipt/cut. No real account, money movement, publication or device run is authorized by this design.
