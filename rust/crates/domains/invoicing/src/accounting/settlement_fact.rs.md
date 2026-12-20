<!-- Distinguish observation from applied payment; planned design only, no implementation claimed. -->

# Ownership

This file owns Typed settlement evidence.

# Does not own

This file does not own Provider payments.

# Invariants

Use application receipt with exact scope to reduce balance once.

# Integration

~~~text
AR receipt
   ↓
Distinguish observation from applied payment
   ↓
Accounting
~~~

# Scalability

Page receipts.

# Determinism

Pin amount and source.

# Resource safety

No automatic apply.

# Errors

AllocationUnverified.

# Serialization

Source observation and application IDs.

# Testing

**Proposed; NotRun.** Observed USD30 leaves USD100; applied once leaves USD70.
