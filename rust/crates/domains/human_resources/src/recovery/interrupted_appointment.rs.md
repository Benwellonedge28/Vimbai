<!-- Original appointment outcome after interruption; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve admitted appointment without duplicating stage.

# Does not own

This file does not own creating Payroll or granting access.

# Invariants

Future acceptance not operative job even after same-ID recovery; original owner result only.

# Integration

~~~text
Original appointment operation/readback and effective evidence
   ↓
Original appointment outcome after interruption
   ↓
HR recovery
~~~

# Scalability

Index by scoped ID and version.

# Determinism

Match exact original digest on resume.

# Resource safety

No early activation from attempt status.

# Errors

OutcomeUnknown, AppointmentNotEffective.

# Serialization

Keep original stage proof and pending start separately.

# Testing

**Proposed; NotRun.** Recover pre-start acceptance once without extra payroll effect.
