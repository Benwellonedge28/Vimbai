<!-- Maintain stable organisation mapping at cutover; planned design only, no implementation claimed. -->

# Ownership

This file owns maintain stable organisation mapping at cutover for OrganisationId, BookId and source mapping revision.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Changed mappings fail even when counts agree

# Integration

~~~text
Scoped OrganisationId, BookId and source mapping revision
   ↓
Maintain stable organisation mapping at cutover
   ↓
Authorized organisation reference review
~~~

# Scalability

Index scoped organisation reference at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior organisation reference unchanged.

# Serialization

Versioned scope, OrganisationId, BookId and source mapping revision, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Equal counts with redirected restriction source fail cutover.
