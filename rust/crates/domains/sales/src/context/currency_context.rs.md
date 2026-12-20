<!-- Retain exact transaction and consideration currencies; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain exact transaction and consideration currencies.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Nominal equality across differing currencies cannot reconcile

# Integration

~~~text
Common currency and approved terms evidence
   ↓
Retain exact transaction and consideration currencies
   ↓
Commercial comparison
~~~

# Scalability

Index or page the scoped currency_context evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing currency_context

# Resource safety

Enforce permission before reading and limit currency_context data to configured bounds; no unsafe Rust

# Errors

Missing or revoked currency_context evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for currency_context

# Testing

**Proposed; NotRun.** Equal nominal sale and purchase in unlike currencies remains unmatched
