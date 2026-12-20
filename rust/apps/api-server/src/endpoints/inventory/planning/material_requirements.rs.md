<!-- Planned requirement projection; planned design only, no implementation claimed. -->

# Ownership

This file owns planned requirement projection. The planned target `src/endpoints/inventory/planning/material_requirements.rs` is declared in its pinned owner design, line 2031.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

Separate derived requirement from reserved stock or recognized consumption and retain bill-of-material edition.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Planned requirement projection
   ↓
Qualified result reader or regression harness
~~~

# Scalability

No semantic limit is imposed on scoped records; return explicit incomplete status at configured budgets.

# Determinism

Freeze owner ID, requested edition and source checkpoint; order equal-cut rows by stable scoped ID.

# Resource safety

Use safe Rust. Bound I/O by a caller budget; cancel without recording an owner effect.

# Errors

MissingOwnerEvidence, UnsupportedEdition, IncompleteCoverage. Preserve confirmed prior observations.

# Serialization

Keep evidence state, owner identity and edition distinct; unknown cannot serialize as zero or accepted.

# Testing

**Proposed; NotRun.** Request 5 units without reservation evidence; confirmed reserves remain stable.
