<!-- Scoped batch traceability reading; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped batch traceability reading. The planned target `src/endpoints/inventory/traceability/batches.rs` is declared in its pinned owner design, line 1997.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

Display lot label is not a scoped batch identity; preserve immutable owner batch ID and item.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Scoped batch traceability reading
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

**Proposed; NotRun.** Two owners reuse label B-1; read returns only the matching owner's history.
