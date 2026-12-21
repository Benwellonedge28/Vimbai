<!-- Compare source partner affiliations exactly; planned design only, no implementation claimed. -->

# Ownership

This file owns compare source partner affiliations exactly for PartnerSnapshot, registry scope and source bindings.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Equal cardinality and totals are insufficient migration evidence

# Integration

~~~text
Scoped PartnerSnapshot, registry scope and source bindings
   ↓
Compare source partner affiliations exactly
   ↓
Authorized partnership registry view
~~~

# Scalability

Index scoped partnership registry and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior partnership registry unchanged.

# Serialization

Versioned scope, PartnerSnapshot, registry scope and source bindings, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Changed partner binding blocks cutover.
