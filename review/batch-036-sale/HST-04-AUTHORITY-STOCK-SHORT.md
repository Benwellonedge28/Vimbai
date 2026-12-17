# HST-04-AUTHORITY-STOCK-SHORT

**Status:** Proposed / NotRun. **Stage owner:** Identity, Tenancy, Access Control and Security. This is a logical interface obligation, not a claim that a Rust type or route exists.

## Explicit inputs

PrincipalRef, Book and operation scope, current capability and written decision refs. Use the shared immutable source, scope and intent references described in [the sale handoff](../BATCH-036-HUSTLE-SALE-HANDOFF.md).

## Stage contract

Verify operation-specific authority at admission and effect fences. No cached grant or other Book fallback.

## Scenario and required outcome

Three units requested, only two available and no negative-stock/backorder policy.

Stage outcome: Stock-view right isn't authority to oversell.

Whole-slice reference: Stock refusal; preserve unmatched tender evidence if present. Stock two, no new sales or accounting effect.

Independently witness the required owner state before and after; retain exact Book, intent, currency/unit, version and receipt/cut. No real account, money movement, publication or device run is authorized by this design.
