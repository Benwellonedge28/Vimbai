<!-- Bind seller-local customer views; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind seller-local customer views.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

No seller gets unrelated counterparty data

# Integration

~~~text
Customer facts and seller grants
   ↓
Bind seller-local customer views
   ↓
Order splitting
~~~

# Scalability

Index or page the scoped customer_context evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing customer_context

# Resource safety

Enforce permission before reading and limit customer_context data to configured bounds; no unsafe Rust

# Errors

Missing or revoked customer_context evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for customer_context

# Testing

**Proposed; NotRun.** Seller A sees only its six units and allowed buyer fields
