<!-- Downstream outcome reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve original operation after uncertain materialization.

# Does not own

This file does not own executing another budget command.

# Invariants

Known transaction but unknown aggregate requires original lookup or qualified read reconciliation before handling any rerun.

# Integration

~~~text
Original authorization and typed Budgeting evidence
   ↓
Downstream outcome reconciliation
   ↓
Project recovery planner
~~~

# Scalability

Batch lookups under explicit budgets.

# Determinism

Keep exact original semantic keys.

# Resource safety

Unknown does not license repeated invocation.

# Errors

OutcomeUnknown.

# Serialization

Persist confirmed evidence and unresolved aggregate status separately.

# Testing

**Proposed; NotRun.** Interrupt between write and aggregate; no duplicate request.
