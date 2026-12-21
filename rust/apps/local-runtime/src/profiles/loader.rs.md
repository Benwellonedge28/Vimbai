<!-- Read-only profile source and parse result; planned design only, no implementation claimed. -->

# Ownership

This file owns read-only profile source and parse result. The planned target `src/profiles/loader.rs` is declared in its pinned owner design, line 748.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

Distinguish absence, unsupported edition and parse failure without overriding restored configuration.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Read-only profile source and parse result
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

**Proposed; NotRun.** A corrupt profile and unavailable store return separate errors; no default write or replacement Book.
