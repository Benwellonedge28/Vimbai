<!-- Stage new service definition under scoped identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Stage new service definition under scoped identity.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Lost reply must resolve single original operation

# Integration

~~~text
Approved definition input and migration source IDs
   ↓
Stage new service definition under scoped identity
   ↓
Catalogue registry
~~~

# Scalability

Index or page the scoped creation evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing creation

# Resource safety

Enforce permission before reading and limit creation data to configured bounds; no unsafe Rust

# Errors

Missing or revoked creation evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for creation

# Testing

**Proposed; NotRun.** Retry original service import with swapped source refs blocked
