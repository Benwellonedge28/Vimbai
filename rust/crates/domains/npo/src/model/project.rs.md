<!-- Retain programme target and verified outcomes separately; planned design only, no implementation claimed. -->

# Ownership

This file owns retain programme target and verified outcomes separately for ProjectId, PlanRevision and observed participation counts.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Do not report targets as delivered

# Integration

~~~text
Scoped ProjectId, PlanRevision and observed participation counts
   ↓
Retain programme target and verified outcomes separately
   ↓
Authorized project review
~~~

# Scalability

Index scoped project at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior project unchanged.

# Serialization

Versioned scope, ProjectId, PlanRevision and observed participation counts, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** 100 target, 70 registrations and 50 deliveries remain distinct.
