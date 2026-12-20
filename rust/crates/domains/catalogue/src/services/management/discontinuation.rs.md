<!-- Record service retirement with effective date; planned design only, no implementation claimed. -->

# Ownership

This file owns Record service retirement with effective date.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Retirement must preserve historical quote links

# Integration

~~~text
Owner-approved retirement decision
   ↓
Record service retirement with effective date
   ↓
Listing and history
~~~

# Scalability

Index or page the scoped discontinuation evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing discontinuation

# Resource safety

Enforce permission before reading and limit discontinuation data to configured bounds; no unsafe Rust

# Errors

Missing or revoked discontinuation evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for discontinuation

# Testing

**Proposed; NotRun.** Discontinued service still resolves old quote
