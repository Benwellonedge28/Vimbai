<!-- Original payroll correction replay; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve same scoped mutation and preserve outcome.

# Does not own

This file does not own minting new operations or invoking provider payout.

# Invariants

Owner reply loss preserves one approved correction; revoked offline action cannot become official.

# Integration

~~~text
Original payroll correction ID, digest and current authority
   ↓
Original payroll correction replay
   ↓
Payroll recovery
~~~

# Scalability

Index pending operations per run scope.

# Determinism

Read exact original result before considering retry.

# Resource safety

Unknown does not authorize new ID.

# Errors

OutcomeUnknown and IntentConflict.

# Serialization

Preserve original scoped operation IDs and receipts.

# Testing

**Proposed; NotRun.** Crash after commit; verify no second adjustment or financial request.
