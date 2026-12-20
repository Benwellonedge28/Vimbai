<!-- Registered local endpoint version metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns registered local endpoint version metadata. The planned target `src/instance/endpoint_descriptor.rs` is declared in its pinned owner design, line 857.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

A descriptor is neither connectivity, readiness nor authority.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Registered local endpoint version metadata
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

**Proposed; NotRun.** Restored directory shows endpoint descriptor while store unavailable; retain descriptor without asserting service ready.
