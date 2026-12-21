<!-- Qualify permitted purpose; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify permitted purpose for ProgrammeRef, RestrictionCut and CandidatePurpose.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Do not default to unrestricted for missing purpose

# Integration

~~~text
Scoped ProgrammeRef, RestrictionCut and CandidatePurpose
   ↓
Qualify permitted purpose
   ↓
Authorized permitted use view
~~~

# Scalability

Index scoped permitted use and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior permitted use unchanged.

# Serialization

Versioned scope, ProgrammeRef, RestrictionCut and CandidatePurpose, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** A purpose matches A rules and B is not eligible.
