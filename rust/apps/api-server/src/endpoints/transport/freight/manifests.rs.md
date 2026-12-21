<!-- Freight manifest edition preview; planned design only, no implementation claimed. -->

# Ownership

This file owns freight manifest edition preview. The planned target `src/endpoints/transport/freight/manifests.rs` is declared in its pinned owner design, line 2108.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

Preserve dispatched, received and accepted quantities independently for one exact manifest edition.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Freight manifest edition preview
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

**Proposed; NotRun.** For 10 dispatched, 8 received and 7 accepted, expose all three counts rather than duplicate 10.
