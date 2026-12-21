<!-- Grade registry cutover parity; planned design only, no implementation claimed. -->

# Ownership

This file owns comparing immutable source and target relationship snapshots before activation.

# Does not own

This file does not own activating import or mutating existing references.

# Invariants

Identical row counts and equal casefold labels cannot qualify a wrong grade target; stale aliases remain independently attributable.

# Integration

~~~text
Qualified original and staged manifests
   ↓
Grade registry cutover parity
   ↓
Catalogue cutover verification
~~~

# Scalability

Stream exact source/target identity diffs.

# Determinism

Pin before/after snapshots and mapping edition.

# Resource safety

Keep original registry authoritative if mismatch.

# Errors

WrongGradeLink, MissingLink and CoverageIncomplete differ.

# Serialization

Store stable checked relations, expected/actual IDs and typed result.

# Testing

**Proposed; NotRun.** Same counts with one wrong commodity-to-grade ref blocks qualified activation.
