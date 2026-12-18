# HST-09-JOURNAL-STOCK-SHORT

**Status:** Proposed / NotRun. **Stage owner:** Accounting prepares; Ledger Core validates. This is a logical interface obligation, not a claim that a Rust type or route exists.

## Explicit inputs

Exact Money lines, chart revision, current period, evidence refs and intent digest. Use the shared immutable source, scope and intent references described in [the sale handoff](../BATCH-036-HUSTLE-SALE-HANDOFF.md).

## Stage contract

Qualified candidate only, double-entry exact per currency; actual writer still owns commit. No guessed account numbers.

## Scenario and required outcome

Three units requested, only two available and no negative-stock/backorder policy.

Stage outcome: No revenue-only posting on inventory refusal.

Whole-slice reference: Stock refusal; preserve unmatched tender evidence if present. Stock two, no new sales or accounting effect.

Independently witness the required owner state before and after; retain exact Book, intent, currency/unit, version and receipt/cut. No real account, money movement, publication or device run is authorized by this design.
