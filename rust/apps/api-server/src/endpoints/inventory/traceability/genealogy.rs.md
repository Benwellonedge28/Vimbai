<!-- Lot genealogy view; planned design only, no implementation claimed. -->

# Ownership

This file owns lot genealogy view. The planned target `src/endpoints/inventory/traceability/genealogy.rs` is declared in its pinned owner design, line 2000.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

An unproven parent link remains missing instead of joining matching display labels.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Lot genealogy view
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

**Proposed; NotRun.** A child has two possible parent labels and no owner parent ID; report an unresolved link.
