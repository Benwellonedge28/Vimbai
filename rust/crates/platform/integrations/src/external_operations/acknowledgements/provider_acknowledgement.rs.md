<!-- Provider file acceptance only; planned design only, no implementation claimed. -->

# Ownership

This file owns binding acknowledgement to original scoped transfer.

# Does not own

This file does not own accepting statement records or settlement.

# Invariants

Provider acknowledgement proves only transfer acceptance until Banking independently qualifies file application.

# Integration

~~~text
Provider acceptance evidence
   ↓
Provider file acceptance only
   ↓
Operation status and Banking reconciliation
~~~

# Scalability

Resolve by scoped operation, page unmatched items.

# Determinism

Pin file and provider observation references.

# Resource safety

No sensitive cross-scope details or uncertain resubmission.

# Errors

ReferenceMismatch and Unknown differ from accepted transfer.

# Serialization

Keep transfer acknowledgment separate from domain evidence.

# Testing

**Proposed; NotRun.** Accepted bank file with no Banking receipt does not change balances or status to applied.
