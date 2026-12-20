<!-- Disputed service scope; planned design only, no implementation claimed. -->

# Ownership

This file owns record one unresolved service portion without reclassifying admitted parts.

# Does not own

This file does not own resolving dispute or charging funds.

# Invariants

Qualified six of seven remain accepted; one under review not cancelled, accepted or refunded by dispute flag.

# Integration

~~~text
Evidence and scoped unresolved service portion
   ↓
Disputed service scope
   ↓
Service exceptions
~~~

# Scalability

Keep independently identifiable disputed slice.

# Determinism

Pin request revision and original accepted proof.

# Resource safety

No modification of original six.

# Errors

DisputePending, WrongBeneficiary.

# Serialization

Carry disputed quantity and approved refs.

# Testing

**Proposed; NotRun.** Flag one held unit, six accepted unchanged, no refund.
