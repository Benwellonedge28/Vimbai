# HST-04-AUTHORITY-REVOKED

**Status:** Proposed / NotRun. **Stage owner:** Identity, Tenancy, Access Control and Security. This is a logical interface obligation, not a claim that a Rust type or route exists.

## Explicit inputs

PrincipalRef, Book and operation scope, current capability and written decision refs. Use the shared immutable source, scope and intent references described in [the sale handoff](../BATCH-036-HUSTLE-SALE-HANDOFF.md).

## Stage contract

Verify operation-specific authority at admission and effect fences. No cached grant or other Book fallback.

## Scenario and required outcome

Original cash draft authorized locally; operator's protected sale action revoked before reconnect.

Stage outcome: Current revocation refuses protected effects.

Whole-slice reference: Keep permitted restricted draft; current authority refuses new effects. No fallback Book or automatic fresh request.

Independently witness the required owner state before and after; retain exact Book, intent, currency/unit, version and receipt/cut. No real account, money movement, publication or device run is authorized by this design.
