<!-- Observed installed-capability list; planned design only, no implementation claimed. -->

# Ownership

This file owns observed installed-capability list. The planned target `src/capabilities/installed.rs` is declared in its pinned owner design, line 782.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

Installed records preserve component revision and origin but do not imply activation.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Observed installed-capability list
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

**Proposed; NotRun.** One installed marker exists in a restored directory without owner readiness; record installed and not ready.
