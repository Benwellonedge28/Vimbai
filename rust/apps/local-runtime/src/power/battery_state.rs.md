<!-- Battery state measurement metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns battery state measurement metadata. The planned target `src/power/battery_state.rs` is declared in its pinned owner design, line 1555.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

Unavailable measurement is unknown, distinct from a valid zero; observation does not certify a successful checkpoint.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Battery state measurement metadata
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

**Proposed; NotRun.** After simulated power loss there is no measurement; report unknown and leave checkpoint validity to persisted evidence.
