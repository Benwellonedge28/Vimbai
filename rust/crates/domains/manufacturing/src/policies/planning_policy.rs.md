<!-- Represent capacity as planning evidence only; planned design only, no implementation claimed. -->

# Ownership

This file owns represent capacity as planning evidence only for PlanningPolicy, AvailabilityReceipt and interval.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

No reservation proof from schedule draft or machine execution from schedule

# Integration

~~~text
Scoped PlanningPolicy, AvailabilityReceipt and interval
   ↓
Represent capacity as planning evidence only
   ↓
Authorized planning policy view
~~~

# Scalability

Index by scoped planning policy key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for planning policy.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, PlanningPolicy, AvailabilityReceipt and interval, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Two approved same-slot requests have at most one qualified commitment.
