<!-- Draft claim and receipt reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns compare eligible serviced rides and scoped claim acknowledgment.

# Does not own

This file does not own applying for subsidy or posting.

# Invariants

Intersection four of qualifying service seven and eligibility five establishes draft basis only.

# Integration

~~~text
Qualified eligibility/service sets and claim receipt
   ↓
Draft claim and receipt reconciliation
   ↓
Subsidy review
~~~

# Scalability

Join scoped ride IDs once.

# Determinism

Pin independent set revisions and period.

# Resource safety

No settlement or posted status from acknowledgment.

# Errors

ClaimCoverageMismatch, SettlementUnknown.

# Serialization

Keep basis count and provider acknowledgment independent.

# Testing

**Proposed; NotRun.** Four appears with no settlement or posting by default.
