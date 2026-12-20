<!-- Pinned payroll terms reference; planned design only, no implementation claimed. -->

# Ownership

This file owns carry authoritative rate and quantity-basis reference to Payroll.

# Does not own

This file does not own calculating taxes or executing pay.

# Invariants

Current terms cannot replace prior qualified USD10/hour snapshot; new adjustment requires coherent evidence.

# Integration

~~~text
Approved terms by period and exact source units
   ↓
Pinned payroll terms reference
   ↓
Payroll calculation input
~~~

# Scalability

Resolve scoped terms in batches.

# Determinism

Pin rate Money and unit revision.

# Resource safety

Missing terms no guessed rate.

# Errors

TermsUnverified, UnitMismatch.

# Serialization

Keep original rate and qualified correction basis refs.

# Testing

**Proposed; NotRun.** Verify 24×10 and separate +2×10 candidate.
