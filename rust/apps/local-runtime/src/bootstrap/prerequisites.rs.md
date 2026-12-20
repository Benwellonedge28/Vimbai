<!-- Bootstrap prerequisite state projection; planned design only, no implementation claimed. -->

# Ownership

This file owns bootstrap prerequisite state projection. The planned target `src/bootstrap/prerequisites.rs` is declared in its pinned owner design, line 622.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

Evaluate profile, directory and owner availability independently; a successful directory open cannot substitute for a missing owner.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Bootstrap prerequisite state projection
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

**Proposed; NotRun.** A restored readable directory with store unavailable reports directory validation pass, owner readiness unavailable and no empty fallback.
