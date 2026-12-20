<!-- Separate authorized release evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns separate authorized release evidence for BoardEdition, original restriction and owner receipt.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

An earlier approval cannot qualify release after authority removed

# Integration

~~~text
Scoped BoardEdition, original restriction and owner receipt
   ↓
Separate authorized release evidence
   ↓
Authorized release evidence view
~~~

# Scalability

Index scoped release evidence and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior release evidence unchanged.

# Serialization

Versioned scope, BoardEdition, original restriction and owner receipt, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** No confirmed release with old signature under updated board.
