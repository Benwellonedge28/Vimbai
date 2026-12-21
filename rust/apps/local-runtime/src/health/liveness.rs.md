<!-- Local process observation; planned design only, no implementation claimed. -->

# Ownership

This file owns local process observation. The planned target `src/health/liveness.rs` is declared in its pinned owner design, line 1631.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

A live process need not be ready nor have finished its durable checkpoint.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Local process observation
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

**Proposed; NotRun.** During pending shutdown, alive true and readiness false coexist; retain last durable checkpoint separately.
