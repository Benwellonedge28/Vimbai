<!-- Compensation revision evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns validate exact effective successor terms against predecessor.

# Does not own

This file does not own authorizing retroactive pay effect.

# Invariants

Changed compensation may qualify only approved new scope, not amend prior closed results.

# Integration

~~~text
Proposed terms and current approval
   ↓
Compensation revision evidence
   ↓
Compensation review
~~~

# Scalability

Scope revisions by worker and role.

# Determinism

Compute semantic digest from original approved terms.

# Resource safety

Reject stale or unauthorized revisions.

# Errors

CompensationRevisionConflict.

# Serialization

Record predecessor/successor and approval refs.

# Testing

**Proposed; NotRun.** Proposal alone doesn't change USD240 earlier run.
