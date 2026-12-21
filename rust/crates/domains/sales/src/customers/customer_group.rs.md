<!-- Associate scoped customer groups for filtering; planned design only, no implementation claimed. -->

# Ownership

This file owns Associate scoped customer groups for filtering.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Groups do not expand seller audience

# Integration

~~~text
Scoped membership evidence
   ↓
Associate scoped customer groups for filtering
   ↓
Commercial views
~~~

# Scalability

Index or page the scoped customer_group evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing customer_group

# Resource safety

Enforce permission before reading and limit customer_group data to configured bounds; no unsafe Rust

# Errors

Missing or revoked customer_group evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for customer_group

# Testing

**Proposed; NotRun.** Same group name in two sellers never unifies visibility
