# HST-09-JOURNAL-CASH

**Status:** Proposed / NotRun. **Stage owner:** Accounting prepares; Ledger Core validates. This is a logical interface obligation, not a claim that a Rust type or route exists.

## Explicit inputs

Exact Money lines, chart revision, current period, evidence refs and intent digest. Use the shared immutable source, scope and intent references described in [the sale handoff](../BATCH-036-HUSTLE-SALE-HANDOFF.md).

## Stage contract

Qualified candidate only, double-entry exact per currency; actual writer still owns commit. No guessed account numbers.

## Scenario and required outcome

Synthetic sale three units at 4 USD, exact cost 2 USD per unit, ten initially available, cash observed 12 USD.

Stage outcome: Dr cash 12 and COGS 6; Cr sales 12 and inventory 6, totals 18 USD.

Whole-slice reference: After matching owner receipts: revenue 12, COGS 6, gross profit 6, cash observation 12, AR zero, stock seven.

Independently witness the required owner state before and after; retain exact Book, intent, currency/unit, version and receipt/cut. No real account, money movement, publication or device run is authorized by this design.
