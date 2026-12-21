<!-- Timetable edition projection; planned design only, no implementation claimed. -->

# Ownership

This file owns timetable edition projection. The planned target `src/endpoints/transport/network/schedules.rs` is declared in its pinned owner design, line 2085.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

Promised departure and observed departure remain separate by zone and service date.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Timetable edition projection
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

**Proposed; NotRun.** When planned departure is 07:00 but no actual event exists, actual departure remains unknown.
