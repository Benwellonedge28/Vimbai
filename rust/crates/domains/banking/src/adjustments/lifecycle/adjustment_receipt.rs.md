<!-- Resolve original posted adjustment; planned design only, no implementation claimed. -->

# Ownership

This file owns Independent durable proof.

# Does not own

This file does not own Creating new journal.

# Invariants

Use original owner operation ID; unknown read remains unresolved.

# Integration

~~~text
Qualified Ledger receipt
   ↓
Resolve original posted adjustment
   ↓
Banking projection
~~~

# Scalability

Index original IDs.

# Determinism

Pin proof version.

# Resource safety

No new posting ID.

# Errors

OutcomeUnknown.

# Serialization

Original request and committed receipt.

# Testing

**Proposed; NotRun.** Lost USD5 posting reply resolves once.
