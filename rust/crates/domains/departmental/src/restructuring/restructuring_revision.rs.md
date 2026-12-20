<!-- Successor restructure proposal version; planned design only, no implementation claimed. -->

# Ownership

This file owns record changes requiring renewed review.

# Does not own

This file does not own automatically inheriting approvals.

# Invariants

Changing proposal invalidates applicability of earlier approval, keeps both for review.

# Integration

~~~text
Approved predecessor and edited candidate
   ↓
Successor restructure proposal version
   ↓
Approval coordinator
~~~

# Scalability

Page revisions within one scoped request lineage.

# Determinism

Pin exact authority and digest per revision.

# Resource safety

Never mutate affected departments on draft edit.

# Errors

ApprovalSuperseded.

# Serialization

Retain two revisions and independent current decision.

# Testing

**Proposed; NotRun.** Append R2 after R1 approval; no R2 execution.
