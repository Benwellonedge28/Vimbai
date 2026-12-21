<!-- Resolve referent and quantity links for offer lines; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve referent and quantity links for offer lines.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Same name not proof of exact component

# Integration

~~~text
Catalogue item edition and approved bundle source
   ↓
Resolve referent and quantity links for offer lines
   ↓
Offer line resolver
~~~

# Scalability

Index or page the scoped offering_item evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing offering_item

# Resource safety

Enforce permission before reading and limit offering_item data to configured bounds; no unsafe Rust

# Errors

Missing or revoked offering_item evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for offering_item

# Testing

**Proposed; NotRun.** Two-piece bundle and substitute maintain exact IDs
