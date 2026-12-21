<!-- Preserve prior cutoffs on amended records; planned design only, no implementation claimed. -->

# Ownership

This file owns effective/recorded amendment lineage.

# Does not own

This file does not own payment or ledger effect.

# Invariants

Authorized backdated correction creates distinct restatement view; original recorded cut immutable

# Integration

~~~text
Approved change authority and owner scope
   ↓
Preserve prior cutoffs on amended records
   ↓
Historical register
~~~

# Scalability

Index affected owner and edition only

# Determinism

Exact OperationId/digest and expected prior edition

# Resource safety

No replay effects from stale offline draft

# Errors

AuthorityStale or IntentDigestConflict

# Serialization

AmendmentId, effective and recorded cuts, predecessor

# Testing

**Proposed; NotRun.** Revoked authority at reconnect leaves draft only; previously committed replay returns once.
