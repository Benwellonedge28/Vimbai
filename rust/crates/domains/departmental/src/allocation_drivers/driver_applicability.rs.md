<!-- Headcount driver eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns validate measured headcount basis rather than equal sharing.

# Does not own

This file does not own authorizing allocations or journals.

# Invariants

2:1 qualified headcount supports 60/30 from USD90; legacy 45/45 cannot qualify measured result.

# Integration

~~~text
Costing rule and qualified headcount evidence
   ↓
Headcount driver eligibility
   ↓
Allocation candidate review
~~~

# Scalability

Evaluate approved partitions and dated drivers.

# Determinism

Pin applicable methodology edition.

# Resource safety

No fallback to legacy equal shares.

# Errors

DriverInapplicable, EvidenceMissing.

# Serialization

Keep calculation basis and eligible headcount refs.

# Testing

**Proposed; NotRun.** Check legacy equal share does not pass measured outcome.
