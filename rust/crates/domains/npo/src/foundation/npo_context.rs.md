<!-- Pin governance edition in NPO context; planned design only, no implementation claimed. -->

# Ownership

This file owns pin governance edition in npo context for BookId, BoardEdition and EffectScope.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

An old board approval cannot authorize new action

# Integration

~~~text
Scoped BookId, BoardEdition and EffectScope
   ↓
Pin governance edition in NPO context
   ↓
Authorized npo context view
~~~

# Scalability

Index scoped npo context and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior npo context unchanged.

# Serialization

Versioned scope, BookId, BoardEdition and EffectScope, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Removed signatory's old approval leaves fund unchanged.
