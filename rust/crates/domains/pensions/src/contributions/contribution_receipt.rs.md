<!-- Partial fund receipt reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns binding an observed fund receipt to scoped member allocation evidence.

# Does not own

This file does not own payroll deductions, custody or posting.

# Invariants

Keep deducted, received and allocated amounts separate and require fund-owner evidence.

# Integration

~~~text
Deduction record and independent receipt
   ↓
Partial fund receipt reconciliation
   ↓
Contribution reconciliation
~~~

# Scalability

Page by scheme, member and period.

# Determinism

Bind original receipt and allocation revisions.

# Resource safety

Never trigger settlement from a receipt record.

# Errors

WrongMember, AlreadyApplied and Unconfirmed differ.

# Serialization

Persist three exact amounts with scoped refs.

# Testing

**Proposed; NotRun.** USD100 deducted and USD80 confirmed leaves USD20 outstanding after one allocation.
