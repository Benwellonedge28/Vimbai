<!-- Charter proof scope; planned design only, no implementation claimed. -->

# Ownership

This file owns match original charter artifacts and approval references.

# Does not own

This file does not own issuing approvals.

# Invariants

Matching display title on changed scope cannot substitute original rev3 evidence for rev4.

# Integration

~~~text
Charter artifact refs and edition-scoped approval
   ↓
Charter proof scope
   ↓
Initiation validator
~~~

# Scalability

Batch exact evidence-reference checks.

# Determinism

Compare edition and digest.

# Resource safety

Avoid restricted artifact links on mismatch.

# Errors

ApprovalScopeMismatch.

# Serialization

Carry frozen digest and independent decision ref.

# Testing

**Proposed; NotRun.** Rev4 with rev3 receipt yields rejected registration condition.
