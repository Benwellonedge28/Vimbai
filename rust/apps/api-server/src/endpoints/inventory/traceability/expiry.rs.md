<!-- Batch expiry metadata projection; planned design only, no implementation claimed. -->

# Ownership

This file owns batch expiry metadata projection. The planned target `src/endpoints/inventory/traceability/expiry.rs` is declared in its pinned owner design, line 1999.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

Missing expiry date is unknown rather than infinite or expired and cannot release stock.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Batch expiry metadata projection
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

**Proposed; NotRun.** Lot A no date, Lot B tomorrow; report unknown for A, not expired for B at today's cutoff.
