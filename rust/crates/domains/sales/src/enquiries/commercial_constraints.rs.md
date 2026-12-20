<!-- Record currency and scope restrictions; planned design only, no implementation claimed. -->

# Ownership

This file owns Record currency and scope restrictions.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Currencies not normalized from display amount

# Integration

~~~text
Proposed terms and Common values
   ↓
Record currency and scope restrictions
   ↓
Quote screening
~~~

# Scalability

Index or page the scoped commercial_constraints evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing commercial_constraints

# Resource safety

Enforce permission before reading and limit commercial_constraints data to configured bounds; no unsafe Rust

# Errors

Missing or revoked commercial_constraints evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for commercial_constraints

# Testing

**Proposed; NotRun.** USD and measured commodity shown separately
