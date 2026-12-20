<!-- Beneficiary acceptance is separate from service delivery; planned design only, no implementation claimed. -->

# Ownership

This file owns consumed acceptance quantity on exact request revision.

# Does not own

This file does not own dispatching stock, pricing, recognizing revenue or posting.

# Invariants

Require beneficiary evidence bound to exact revision and independently verified delivered quantity. Conditional acceptance consumes only available delivered headroom, not payer approval. Keep remaining request and unresolved delivered portions visible.

# Integration

~~~text
Scoped request, delivery and beneficiary decision
   ↓
Beneficiary acceptance is separate from service delivery
   ↓
Service tracking and costing intake
~~~

# Scalability

Page per partial receipt.

# Determinism

Freeze request, delivery and approval versions plus exact unit.

# Resource safety

Guard competing acceptance; no financial effect.

# Errors

QuantityExceedsDelivered, BeneficiaryMismatch, RequestRevisionChanged.

# Serialization

Request/delivery/acceptance IDs and exact disjoint quantities.

# Testing

**Proposed; NotRun.** 10 requested, 7 delivered, 6 accepted: 1 under review and 3 undispatched. Replay adds zero.
