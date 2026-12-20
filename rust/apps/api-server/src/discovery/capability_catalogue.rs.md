<!-- Advertised capability editions; planned design only, no implementation claimed. -->

# Ownership

This file owns advertised capability editions. The planned target `src/discovery/capability_catalogue.rs` is declared in its pinned owner design, line 4158.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

Capability declared by build is distinct from enabled profile and ready owner.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Advertised capability editions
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

**Proposed; NotRun.** An installed but profile-omitted capability remains unavailable despite catalogue registration.
