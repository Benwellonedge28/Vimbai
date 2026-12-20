<!-- Active status independent from notice; planned design only, no implementation claimed. -->

# Ownership

This file owns read current owner-confirmed operative employment state.

# Does not own

This file does not own revoking grants or supplying final payroll.

# Invariants

Future notice acknowledgment is not operative exit; actual exit requires separate confirmations downstream.

# Integration

~~~text
Notice, effective-date proof and qualified status receipt
   ↓
Active status independent from notice
   ↓
Employment status projection
~~~

# Scalability

Page active and pending scopes independently.

# Determinism

Pin effective and known-at dates.

# Resource safety

No early access/Payroll effects.

# Errors

ExitPending, StatusUnknown.

# Serialization

Keep notice and effect/receipt states distinct.

# Testing

**Proposed; NotRun.** Before actual exit, status unchanged.
