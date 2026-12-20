<!-- Report independently confirmed leg outcome; planned design only, no implementation claimed. -->

# Ownership

This file owns Report independently confirmed leg outcome.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Canceling future leg does not clear prior completed facts

# Integration

~~~text
Qualified leg status observation
   ↓
Report independently confirmed leg outcome
   ↓
Journey completion view
~~~

# Scalability

Page scoped leg completion evidence at a fixed cut with configured work limits

# Determinism

Pin leg completion identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any leg completion metadata; Safe Rust only

# Errors

Absent or incompatible leg completion evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed leg completion quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Future cancellation leaves historical carried/delivered intact
