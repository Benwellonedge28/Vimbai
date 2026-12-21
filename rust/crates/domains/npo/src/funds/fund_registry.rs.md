<!-- Compare exact restricted fund identity; planned design only, no implementation claimed. -->

# Ownership

This file owns compare exact restricted fund identity for Scoped FundId and restriction bindings.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Matching aggregate counts cannot hide mismatch in restriction refs

# Integration

~~~text
Scoped Scoped FundId and restriction bindings
   ↓
Compare exact restricted fund identity
   ↓
Authorized fund registry view
~~~

# Scalability

Index scoped fund registry and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior fund registry unchanged.

# Serialization

Versioned scope, Scoped FundId and restriction bindings, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Import with one changed restriction refuses publication.
