<!-- Cash-flow report preview at declared cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns cash-flow report preview at declared cutoff. The planned target `src/endpoints/reporting/financial/cash_flow.rs` is declared in its pinned owner design, line 1856.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

Keep observed cash movements separate from accrued draft expenses and unavailable source rows.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Cash-flow report preview at declared cutoff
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

**Proposed; NotRun.** A USD30 draft expense with no cash effect leaves the cash-flow result unchanged; unavailable extracts are not zero.
