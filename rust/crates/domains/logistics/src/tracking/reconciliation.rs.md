<!-- Compare independent tracking and owner receipts; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare independent tracking and owner receipts.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Equal amounts or counts cannot substitute proof identity

# Integration

~~~text
Tracking event and custody outcome refs
   ↓
Compare independent tracking and owner receipts
   ↓
Reconciliation view
~~~

# Scalability

Page scoped reconciliation evidence at a fixed cut with configured work limits

# Determinism

Pin reconciliation identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any reconciliation metadata; Safe Rust only

# Errors

Absent or incompatible reconciliation evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed reconciliation quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Seven accepted with swapped custody holder fails
