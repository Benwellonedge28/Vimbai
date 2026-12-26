> **Do not create this Rust file.** `change` in `revision.rs` does this. Reason and full list: [the folder page](../mod.rs.md). The rest of this page is kept as
> design history.

<!-- Recalculation cannot replace finalized data; planned design only, no implementation claimed. -->

# Ownership

This file owns validate new revision/candidate against closed snapshot.

# Does not own

This file does not own editing closed run or posting payment.

# Invariants

Later approved +2h gives separate adjustment path, not writing into finalized USD240.

# Integration

~~~text
Current closure proof and improved approved inputs
   ↓
Recalculation cannot replace finalized data
   ↓
Payroll candidate preparation
~~~

# Scalability

Run scoped bounded prospective calculations only.

# Determinism

Require expected mutable edition; otherwise use draft correction.

# Resource safety

No overwrite of qualified historic runs.

# Errors

FinalisedRunImmutable.

# Serialization

Keep original scope and proposed recalculation separately.

# Testing

**Proposed; NotRun.** Recalculation request targets closed result; original unchanged.
