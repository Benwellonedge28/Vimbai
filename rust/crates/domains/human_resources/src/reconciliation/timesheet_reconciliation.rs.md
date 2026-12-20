<!-- Scheduled/approved hour separation validation; planned design only, no implementation claimed. -->

# Ownership

This file owns compare timesheet coverage without reclassifying hours.

# Does not own

This file does not own writing Payroll or editing prior run.

# Invariants

8 scheduled, 7 approved and late +1 correction distinct; no implicit history edit.

# Integration

~~~text
Schedule, approval and correction receipts
   ↓
Scheduled/approved hour separation validation
   ↓
Time audit
~~~

# Scalability

Compare covered line sets by assignment.

# Determinism

Freeze original and later cuts.

# Resource safety

No pass from aligned totals after adding later hour.

# Errors

CutMembershipMismatch.

# Serialization

Keep independently qualified measures and prior/current views.

# Testing

**Proposed; NotRun.** Prior report seven unchanged after late correction.
