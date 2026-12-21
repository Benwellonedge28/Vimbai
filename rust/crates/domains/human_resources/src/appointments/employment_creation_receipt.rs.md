<!-- Employment receipt boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify existing employment outcome reference.

# Does not own

This file does not own creating accounts, initiating payroll or settlement.

# Invariants

Appointment qualification alone does not prove employment creation or any downstream effect.

# Integration

~~~text
Qualified employment owner receipt
   ↓
Employment receipt boundary
   ↓
Appointment record
~~~

# Scalability

Lookup by original scoped action ID.

# Determinism

Validate exact subject and approved revision.

# Resource safety

Mismatched receipt must not advance status.

# Errors

EmploymentUnverified and ReceiptMismatch.

# Serialization

Retain appointment and independent receipt.

# Testing

**Proposed; NotRun.** Appointment without employment receipt is not proof of downstream state.
