<!-- Distinguish observed and approved allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish observed and approved allocation for MovementReportCut, receipts and entitled components.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Receipt observation alone doesn't change principal

# Integration

~~~text
Scoped MovementReportCut, receipts and entitled components
   ↓
Distinguish observed and approved allocation
   ↓
Authorized financing movements review
~~~

# Scalability

Page scoped financing movements under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous financing movements unchanged.

# Serialization

Versioned scope, MovementReportCut, receipts and entitled components, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** USD240 shown separately while component coverage pending.
