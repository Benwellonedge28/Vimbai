<!-- Read eligible programme capacity at a fixed cut; planned design only, no implementation claimed. -->

# Ownership

This file owns read eligible programme capacity at a fixed cut for ProgrammeId, FundCut and budget capability.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Budget availability is not authorization for actual fund release

# Integration

~~~text
Scoped ProgrammeId, FundCut and budget capability
   ↓
Read eligible programme capacity at a fixed cut
   ↓
Authorized budget provider review
~~~

# Scalability

Index scoped budget provider at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior budget provider unchanged.

# Serialization

Versioned scope, ProgrammeId, FundCut and budget capability, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** USD40 request at USD30 headroom cannot fully qualify.
