<!-- Bind issue eligibility to approved exact revision; planned design only, no implementation claimed. -->

# Ownership

This file owns bind issue eligibility to approved exact revision for ExpectedArtifactDigest and ReviewerDecisionCut.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No reuse old approvals on material edits

# Integration

~~~text
Scoped ExpectedArtifactDigest and ReviewerDecisionCut
   ↓
Bind issue eligibility to approved exact revision
   ↓
Authorized approval requirements review
~~~

# Scalability

Page indexed approval requirements records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior approval requirements status and immutable history.

# Serialization

Versioned scope, ExpectedArtifactDigest and ReviewerDecisionCut, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** R1 approval doesn't issue R2.
