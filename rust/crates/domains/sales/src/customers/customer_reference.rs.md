<!-- Bind exact scoped customer identifier; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind exact scoped customer identifier.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Same display name never grants cross-seller customer visibility

# Integration

~~~text
Qualified customer and seller scope
   ↓
Bind exact scoped customer identifier
   ↓
Split order projection
~~~

# Scalability

Index or page the scoped customer_reference evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing customer_reference

# Resource safety

Enforce permission before reading and limit customer_reference data to configured bounds; no unsafe Rust

# Errors

Missing or revoked customer_reference evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for customer_reference

# Testing

**Proposed; NotRun.** Two seller views share order counts without unrelated customer IDs
