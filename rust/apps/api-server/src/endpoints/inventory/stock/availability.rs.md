<!-- Available inventory query result; planned design only, no implementation claimed. -->

# Ownership

This file owns available inventory query result. The planned target `src/endpoints/inventory/stock/availability.rs` is declared in its pinned owner design, line 1973.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

Owner unavailability and verified zero differ, with explicit snapshot epoch and unit.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Available inventory query result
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

**Proposed; NotRun.** At cutoff S owner unavailable yields unavailable; at cutoff T owner-confirmed 0 stays verified zero.
