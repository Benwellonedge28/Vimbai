<!-- Use causal contribution lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns use causal contribution lineage for PartnerId, source payment ref and original op.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Conflict when partner changes under same contribution identity

# Integration

~~~text
Scoped PartnerId, source payment ref and original op
   ↓
Use causal contribution lineage
   ↓
Authorized contribution reference view
~~~

# Scalability

Index scoped contribution reference and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior contribution reference unchanged.

# Serialization

Versioned scope, PartnerId, source payment ref and original op, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Lost reply resolves original contribution while reassigned import blocked.
