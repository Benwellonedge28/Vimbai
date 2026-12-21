<!-- Maintain nonbinding enquiry identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Maintain nonbinding enquiry identity.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Starting enquiry cannot create authorized order

# Integration

~~~text
Buyer request and scoped actor
   ↓
Maintain nonbinding enquiry identity
   ↓
Sales inquiry triage
~~~

# Scalability

Index or page the scoped enquiry evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing enquiry

# Resource safety

Enforce permission before reading and limit enquiry data to configured bounds; no unsafe Rust

# Errors

Missing or revoked enquiry evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for enquiry

# Testing

**Proposed; NotRun.** All Book profiles use same enquiry identity semantics
