# HST-09-JOURNAL-PARTIAL-CREDIT

**Status:** Proposed / NotRun. **Stage owner:** Accounting prepares; Ledger Core validates. This is a logical interface obligation, not a claim that a Rust type or route exists.

## Explicit inputs

Exact Money lines, chart revision, current period, evidence refs and intent digest. Use the shared immutable source, scope and intent references described in [the sale handoff](../BATCH-036-HUSTLE-SALE-HANDOFF.md).

## Stage contract

Qualified candidate only, double-entry exact per currency; actual writer still owns commit. No guessed account numbers.

## Scenario and required outcome

Same sale; observe cash 5 USD, explicitly approve 7 USD balance for exact named customer with qualified terms.

Stage outcome: Dr cash 5, AR 7, COGS 6; Cr sales 12 and inventory 6, totals 18 USD.

Whole-slice reference: After verified receipts: revenue 12, cost 6, cash 5, AR 7, stock seven.

Independently witness the required owner state before and after; retain exact Book, intent, currency/unit, version and receipt/cut. No real account, money movement, publication or device run is authorized by this design.
