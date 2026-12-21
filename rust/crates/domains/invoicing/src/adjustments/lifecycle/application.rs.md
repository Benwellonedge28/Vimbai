<!-- Consume qualifying adjustment once; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact remaining capacity.

# Does not own

This file does not own Provider refund.

# Invariants

Require issued and approved note; freeze target and check both versions.

# Integration

~~~text
Issued note and original balance
   ↓
Consume qualifying adjustment once
   ↓
Invoice projection
~~~

# Scalability

Index applied IDs.

# Determinism

Pin native currency.

# Resource safety

No duplicate use.

# Errors

InsufficientCapacity.

# Serialization

Applied receipt and residual.

# Testing

**Proposed; NotRun.** USD10 qualified against USD100 yields USD90 once.
