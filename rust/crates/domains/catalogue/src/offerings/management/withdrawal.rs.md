<!-- Retain withdrawn edition in historical view; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain withdrawn edition in historical view.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Removing active listing does not erase accepted quote links

# Integration

~~~text
Authorized withdrawal event
   ↓
Retain withdrawn edition in historical view
   ↓
Historical quote lookup
~~~

# Scalability

Index or page the scoped withdrawal evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing withdrawal

# Resource safety

Enforce permission before reading and limit withdrawal data to configured bounds; no unsafe Rust

# Errors

Missing or revoked withdrawal evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for withdrawal

# Testing

**Proposed; NotRun.** Withdraw listing while R1 still resolvable
