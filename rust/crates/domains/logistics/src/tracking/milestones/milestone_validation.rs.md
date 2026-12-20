<!-- Check milestone source, version and scoped owner coherence; planned design only, no implementation claimed. -->

# Ownership

This file owns Check milestone source, version and scoped owner coherence.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Equal counts with swapped custodians do not qualify

# Integration

~~~text
Exact custodian and evidence refs
   ↓
Check milestone source, version and scoped owner coherence
   ↓
Migration verification
~~~

# Scalability

Page scoped milestone validation evidence at a fixed cut with configured work limits

# Determinism

Pin milestone validation identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any milestone validation metadata; Safe Rust only

# Errors

Absent or incompatible milestone validation evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed milestone validation quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Wrong custodian replay with matching7 rejected
