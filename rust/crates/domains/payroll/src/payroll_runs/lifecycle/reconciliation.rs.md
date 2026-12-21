<!-- Exact original assignment reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify run reference links by source identity.

# Does not own

This file does not own correcting wrong payroll or initiating money movement.

# Invariants

Equal hours don't prove original assignment link; A2 wrong proof remains unresolved.

# Integration

~~~text
Source-approved time refs and actual run results
   ↓
Exact original assignment reconciliation
   ↓
Run validation review
~~~

# Scalability

Compare original input/output identity sets.

# Determinism

Same cut and authorized currency/quantity basis.

# Resource safety

No matching by totals alone.

# Errors

InputLineageMismatch.

# Serialization

Retain both source/result scoped identities and mismatch reason.

# Testing

**Proposed; NotRun.** Change one assignment while holding equal sum; no qualified reconciliation.
