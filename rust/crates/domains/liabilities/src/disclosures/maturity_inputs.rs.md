<!-- Present approved irregular maturity terms exactly; planned design only, no implementation claimed. -->

# Ownership

This file owns present approved irregular maturity terms exactly for ScheduleRevision, approved dates and exact Money.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Legacy monthly reports do not change authoritative dates

# Integration

~~~text
Scoped ScheduleRevision, approved dates and exact Money
   ↓
Present approved irregular maturity terms exactly
   ↓
Authorized maturity inputs review
~~~

# Scalability

Page scoped maturity inputs under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous maturity inputs unchanged.

# Serialization

Versioned scope, ScheduleRevision, approved dates and exact Money, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** USD150/250/600 on actual due dates.
