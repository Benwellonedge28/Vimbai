<!-- Bind evidence to exact restricted programme; planned design only, no implementation claimed. -->

# Ownership

This file owns Independent reviewed expense candidacy.

# Does not own

This file does not own Financing actions, cash custody, publication or access grants.

# Invariants

An approved commitment is not recorded expenditure or unrestricted balance.

# Integration

~~~text
Commitment fact and programme scope
   ↓
Bind evidence to exact restricted programme
   ↓
Authorized administrative and evidence views
~~~

# Scalability

Page scoped entities under fixed owner cuts.

# Determinism

Pin original IDs and rule/effective editions.

# Resource safety

No implicit state changes or disclosure from a read.

# Errors

ScopeDenied, EvidenceIncomplete.

# Serialization

Retain exact source refs and admissible status separately.

# Testing

**Proposed; NotRun.** **NotRun.** USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available.
