<!-- Registered units do not prove subscription paid; planned design only, no implementation claimed. -->

# Ownership

This file owns unpaid subscription exposure derived from applied evidence.

# Does not own

This file does not own placing securities orders, fund transfers or posting.

# Invariants

Freeze exact subscribed units and approved price, then count only application evidence linked to intended issuer/class, subscriber and Book. Confirmed register status is not payment; overlapping or contradictory applications remain unresolved.

# Integration

~~~text
Subscription terms and independently applied receipt
   ↓
Registered units do not prove subscription paid
   ↓
Ownership and Accounting evidence
~~~

# Scalability

Page full application coverage.

# Determinism

Pin original subscription and approval revision, exact currencies.

# Resource safety

No receipt join by amount alone or funds action.

# Errors

ScopeMismatch, ApplicationUnverified, DuplicateConsumption.

# Serialization

Scoped subscription IDs, exact subscribed/applied/unpaid and owner refs.

# Testing

**Proposed; NotRun.** 10 at USD2 yields USD20, valid applied USD12 leaves USD8 unpaid. Other issuer's receipt gives no credit.
