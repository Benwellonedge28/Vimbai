<!-- Budget reservation vs expenditure; planned design only, no implementation claimed. -->

# Ownership

This file owns bind original confirmed Budgeting commitment proof.

# Does not own

This file does not own allocating money or posting actuals.

# Invariants

USD100 baseline, USD30 reserved, eligible USD70 only where confirmed; not posted spend.

# Integration

~~~text
Baseline and owned Budgeting reservation receipt
   ↓
Budget reservation vs expenditure
   ↓
Budget projection
~~~

# Scalability

Resolve by scoped commitment IDs.

# Determinism

Match exact Money and current budget revision.

# Resource safety

No spend transition from reserve/release alone.

# Errors

AvailabilityUnverified.

# Serialization

Keep budget, reserve and actual refs distinct.

# Testing

**Proposed; NotRun.** Confirmed 30 plus baseline100 doesn't mark 30 spent.
