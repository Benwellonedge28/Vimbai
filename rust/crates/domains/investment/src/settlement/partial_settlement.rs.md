<!-- Custody units and cash receipts settle separately; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped partial delivery evidence and original trade remainder.

# Does not own

This file does not own initiating an order, transferring funds or recognizing financial effects.

# Invariants

Preserve ordered and executed facts behind confirmation cut. Qualify delivered units only from scoped custody evidence bound to the exact instrument issue and trade line. Cash and fee evidence do not fill missing deliveries. Replays or changed payloads cannot make the same custody receipt cover two portions.

# Integration

~~~text
Confirmed execution and qualified custody receipts
   ↓
Custody units and cash receipts settle separately
   ↓
Investment position and Accounting evidence intake
~~~

# Scalability

Stream per-leg evidence with exact outstanding quantity and explicit missing coverage.

# Determinism

Pin trade and instrument issue, unit, custodian and original operation.

# Resource safety

Guard conditional quantity consumption; separate pending and qualified states without moving cash.

# Errors

DeliveryEvidenceMissing, CustodyScopeMismatch, QuantityConflict.

# Serialization

Exact instrument/trade IDs, delivered/unresolved units and separate fee/cash references.

# Testing

**Proposed; NotRun.** 10 units executed with 6 custody-confirmed: 4 unresolved despite cash proof; repeat confirms no more units.
