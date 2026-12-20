<!-- Actual consumer processing reference; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify owning application proof for exact consumed event.

# Does not own

This file does not own executing apply from transport retry.

# Invariants

Apply for event7 once qualifies consumer status despite lost delivery ACK; other events remain independent.

# Integration

~~~text
Original event key and qualified owning consumer result
   ↓
Actual consumer processing reference
   ↓
Coverage verifier
~~~

# Scalability

Resolve receipts by scoped key batches.

# Determinism

Pin consumer epoch and original digest.

# Resource safety

Do not reuse receipts after tenant mismatch.

# Errors

ProcessingProofUnknown, ScopeDenied.

# Serialization

Keep event/receipt references and typed result.

# Testing

**Proposed; NotRun.** Receipt for event7 never qualifies event8 or second apply.
