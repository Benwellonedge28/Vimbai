<!-- Reserve is not recognized spending; planned design only, no implementation claimed. -->

# Ownership

This file owns verify independent Accounting accepted expense input.

# Does not own

This file does not own executing journal or budget payment.

# Invariants

USD30 reservation under USD100 baseline doesn't establish spend; available70 only from qualified Budgeting.

# Integration

~~~text
Budgeting scope and optional independent expense reference
   ↓
Reserve is not recognized spending
   ↓
Expense projection
~~~

# Scalability

Resolve original roles by scoped currency and commitment key.

# Determinism

Keep recognized and reserved amount cuts separate.

# Resource safety

No inference from confirmed budget only.

# Errors

ExpenseUnverified.

# Serialization

Keep approved reserve and absent expense slot separately.

# Testing

**Proposed; NotRun.** Confirm USD30 reserve, no actual expenses in result.
