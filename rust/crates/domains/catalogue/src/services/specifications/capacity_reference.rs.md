<!-- Carry source-cut qualified capacity ref; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry source-cut qualified capacity ref.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Cached number not treated as current qualified capacity

# Integration

~~~text
Independent capacity owner
   ↓
Carry source-cut qualified capacity ref
   ↓
Service projection
~~~

# Scalability

Index or page the scoped capacity_reference evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing capacity_reference

# Resource safety

Enforce permission before reading and limit capacity_reference data to configured bounds; no unsafe Rust

# Errors

Missing or revoked capacity_reference evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for capacity_reference

# Testing

**Proposed; NotRun.** Cached ten stale reported unknown
