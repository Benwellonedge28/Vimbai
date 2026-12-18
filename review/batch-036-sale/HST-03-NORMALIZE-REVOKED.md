# HST-03-NORMALIZE-REVOKED

**Status:** Proposed / NotRun. **Stage owner:** Accounting-facing orchestrator. This is a logical interface obligation, not a claim that a Rust type or route exists.

## Explicit inputs

BookRef, OperationRef, effective cut, Quantity/Unit, Money, policy edition, payload digest. Use the shared immutable source, scope and intent references described in [the sale handoff](../BATCH-036-HUSTLE-SALE-HANDOFF.md).

## Stage contract

Validate exact carrier, source revisions, time and canonical identity. Proposal alone never posts.

## Scenario and required outcome

Original cash draft authorized locally; operator's protected sale action revoked before reconnect.

Stage outcome: Do not create a fresh identity after stale grant.

Whole-slice reference: Keep permitted restricted draft; current authority refuses new effects. No fallback Book or automatic fresh request.

Independently witness the required owner state before and after; retain exact Book, intent, currency/unit, version and receipt/cut. No real account, money movement, publication or device run is authorized by this design.
