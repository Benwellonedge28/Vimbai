<!-- Storage availability and checkpoint status; planned design only, no implementation claimed. -->

# Ownership

This file owns storage availability and checkpoint status. The planned target `src/health/storage_status.rs` is declared in its pinned owner design, line 1634.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

Open, writable, available and checkpointed are independent facts supported by owner evidence.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Storage availability and checkpoint status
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

**Proposed; NotRun.** Shutdown observes store open while checkpoint still pending; do not infer durable drain complete.
