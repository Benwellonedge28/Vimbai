<!-- Retain open estimated remainder; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact as-of residual.

# Does not own

This file does not own Treating estimate as paid.

# Invariants

Subtract approved eligible application only; never propagate supplier claim sizes into accrual data.

# Integration

~~~text
Estimate and qualified applications
   ↓
Retain open estimated remainder
   ↓
Accounting report
~~~

# Scalability

Page immutable applications.

# Determinism

Freeze source cut.

# Resource safety

Reject negative remainder.

# Errors

ResidualInvalid.

# Serialization

Original estimate, applied shares and exact remaining.

# Testing

**Proposed; NotRun.** Matched full USD100 leaves zero residual, not extra exposure.
