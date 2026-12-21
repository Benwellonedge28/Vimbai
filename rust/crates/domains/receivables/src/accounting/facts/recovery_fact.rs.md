<!-- Attach recovery to written-off original; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified recovery fact.

# Does not own

This file does not own Erasing write-off or charging customer.

# Invariants

Require exact original source and distinct uniquely consumed recovery.

# Integration

~~~text
Verified recovery action
   ↓
Attach recovery to written-off original
   ↓
Accounting
~~~

# Scalability

Index recovery refs.

# Determinism

Pin original cut.

# Resource safety

No duplicate capacity.

# Errors

RecoveryConflict.

# Serialization

Write-off and recovery IDs.

# Testing

**Proposed; NotRun.** Qualified later recovery counts once, original remains.
