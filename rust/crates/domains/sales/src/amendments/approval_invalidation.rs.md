<!-- Amendment invalidates approval by covered dependency; planned design only, no implementation claimed. -->

# Ownership

This file owns qualified scope of revised order approvals.

# Does not own

This file does not own issuing permission, reserving stock or posting.

# Invariants

Freeze approved customer, scope, line quantities and prices. Changed dependency invalidates reuse on successor only. Historical approval remains tied to original edition; surviving separate-line approvals do not upgrade the whole successor.

# Integration

~~~text
Approved projection and order diff
   ↓
Amendment invalidates approval by covered dependency
   ↓
Sales action gate
~~~

# Scalability

Page complete dependencies by immutable line and revision.

# Determinism

Pin predecessor, successor and approval cut.

# Resource safety

Require current owner evidence; don't consume approvals during dry run.

# Errors

ApprovalRevisionMismatch, DependencyCoverageUnknown.

# Serialization

Order/line and approval revisions with approved dependency projection.

# Testing

**Proposed; NotRun.** Four units approved on V1, increase to five on V2. V1 remains history and V2 needs qualified approval.
