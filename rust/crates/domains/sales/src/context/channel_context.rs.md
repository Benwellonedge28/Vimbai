<!-- Carry canonical original channel identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry canonical original channel identity.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Channel retry must not create second commercial operation

# Integration

~~~text
POS intake and operation records
   ↓
Carry canonical original channel identity
   ↓
Offline replay resolver
~~~

# Scalability

Index or page the scoped channel_context evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing channel_context

# Resource safety

Enforce permission before reading and limit channel_context data to configured bounds; no unsafe Rust

# Errors

Missing or revoked channel_context evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for channel_context

# Testing

**Proposed; NotRun.** Two matching channel deliveries yield one sale
