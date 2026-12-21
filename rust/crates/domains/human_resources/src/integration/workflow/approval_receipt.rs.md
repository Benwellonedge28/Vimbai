<!-- Workflow receipt proof binding; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify accepted approval on exact evidence item.

# Does not own

This file does not own creating new Workflow decisions or paying staff.

# Invariants

Approval for another assignment or edition fails even if quantity is equal.

# Integration

~~~text
Workflow owner receipt and intended W1/A1 input
   ↓
Workflow receipt proof binding
   ↓
HR admission gate
~~~

# Scalability

Batch receipt verification by scope.

# Determinism

Match worker, assignment, purpose, revision and evidence digest.

# Resource safety

Don't reveal restricted approval context on denial.

# Errors

ApprovalMismatch, ApprovalUnverified.

# Serialization

Store opaque receipt and allowed scope fields.

# Testing

**Proposed; NotRun.** W1/A2 substituted with same hours does not qualify.
