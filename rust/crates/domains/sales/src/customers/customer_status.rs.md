<!-- Represent active eligibility observation independently from caller grant; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent active eligibility observation independently from caller grant.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Active customer does not authorize mutation

# Integration

~~~text
Qualified customer record
   ↓
Represent active eligibility observation independently from caller grant
   ↓
Order review
~~~

# Scalability

Index or page the scoped customer_status evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing customer_status

# Resource safety

Enforce permission before reading and limit customer_status data to configured bounds; no unsafe Rust

# Errors

Missing or revoked customer_status evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for customer_status

# Testing

**Proposed; NotRun.** Active buyer with denied action still blocked
