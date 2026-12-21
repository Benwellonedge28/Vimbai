<!-- Resume custody outcome by original receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve lost reply for same admitted operation.

# Does not own

This file does not own repeating transfer or restoring a writer.

# Invariants

Seven accepted once; lost reply never creates additional custody effect; swapped custodians block activation.

# Integration

~~~text
Original operation and custody proof
   ↓
Resume custody outcome by original receipt
   ↓
Recovery readback
~~~

# Scalability

Index receipts by scoped intent.

# Determinism

Require same digest and custodian identities.

# Resource safety

Unresolved remains without retry under new identity.

# Errors

OutcomeUnknown, CustodyMismatch.

# Serialization

Keep stable original ID and exact amount.

# Testing

**Proposed; NotRun.** After lost reply, validate single receipt for seven only.
