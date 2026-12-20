<!-- Original journal identity recovery fixture after restore; planned design only, no implementation claimed. -->

# Ownership

This file owns original journal identity recovery fixture after restore. The planned target `tests/restoration/no_duplicate_posting.rs` is declared in its pinned owner design, line 2990.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

An absent UI reply does not authorize a new posting when owner evidence confirms the original operation.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Original journal identity recovery fixture after restore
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

**Proposed; NotRun.** Restore before displaying R1 and recover R1 from original identity once; the commit counter stays one.
