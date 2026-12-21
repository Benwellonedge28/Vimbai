<!-- Maintain stable scoped service ID with immutable published terms; planned design only, no implementation claimed. -->

# Ownership

This file owns Maintain stable scoped service ID with immutable published terms.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Renamed offering keeps former links

# Integration

~~~text
Qualified definition publisher
   ↓
Maintain stable scoped service ID with immutable published terms
   ↓
Catalogue service lookup
~~~

# Scalability

Index or page the scoped service_definition evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing service_definition

# Resource safety

Enforce permission before reading and limit service_definition data to configured bounds; no unsafe Rust

# Errors

Missing or revoked service_definition evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for service_definition

# Testing

**Proposed; NotRun.** Existing quote resolves original service after rename
