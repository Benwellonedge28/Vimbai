<!-- Versioned report-cut consistency fixture; planned design only, no implementation claimed. -->

# Ownership

This file owns versioned report-cut consistency fixture. The planned target `tests/financial_integrity/report_checkpoint_consistency.rs` is declared in its pinned owner design, line 5141.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

Equal aggregates do not qualify a newer checkpoint or a mixed snapshot.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Versioned report-cut consistency fixture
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

**Proposed; NotRun.** Cache S1 and load S2 with changed line IDs but same total; either resume pinned S1 or report unavailable, never blend them.
