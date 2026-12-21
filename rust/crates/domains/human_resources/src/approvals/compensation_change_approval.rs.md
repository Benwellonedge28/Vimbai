<!-- Scoped compensation change approval; planned design only, no implementation claimed. -->

# Ownership

This file owns bind approval to exact new terms/period.

# Does not own

This file does not own applying historical compensation automatically.

# Invariants

Original 24h×USD10 remains USD240, existing earlier approval cannot authorize changed late terms.

# Integration

~~~text
Exact candidate change digest and current approver receipt
   ↓
Scoped compensation change approval
   ↓
Compensation administration
~~~

# Scalability

Batch scoped review snapshots.

# Determinism

Pin precise rate, worker and dates.

# Resource safety

Do not backdate or infer run/posting.

# Errors

ApprovalScopeMismatch.

# Serialization

Persist original/candidate decision refs separately.

# Testing

**Proposed; NotRun.** Changed accepted amount requires new approved intent.
