<!-- Preserve declared before-and-after unit basis; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve declared before-and-after unit basis for InterestId, approved quantity revision and declared split ratio.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Candidate quantity conversion cannot change historic recorded units

# Integration

~~~text
Scoped InterestId, approved quantity revision and declared split ratio
   ↓
Preserve declared before-and-after unit basis
   ↓
Authorized interest quantity review
~~~

# Scalability

Index scoped interest quantity at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior interest quantity unchanged.

# Serialization

Versioned scope, InterestId, approved quantity revision and declared split ratio, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** 2-for-1 converts ten to twenty under new edition only.
