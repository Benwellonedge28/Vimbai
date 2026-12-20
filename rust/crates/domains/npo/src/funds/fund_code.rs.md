<!-- Resolve fund by scoped stable code mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve fund by scoped stable code mapping for FundCode, ProgrammeId and owner revision.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Visible code reuse does not move availability between programmes

# Integration

~~~text
Scoped FundCode, ProgrammeId and owner revision
   ↓
Resolve fund by scoped stable code mapping
   ↓
Authorized fund code view
~~~

# Scalability

Index scoped fund code and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior fund code unchanged.

# Serialization

Versioned scope, FundCode, ProgrammeId and owner revision, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** B reuses A's display code but remains ineligible.
