<!-- Retain exact measured duration and applicable offer edition; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain exact measured duration and applicable offer edition.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

New duration or price not retroactive

# Integration

~~~text
Frozen offer edition and declared unit
   ↓
Retain exact measured duration and applicable offer edition
   ↓
Sales quote read model
~~~

# Scalability

Index or page the scoped duration evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing duration

# Resource safety

Enforce permission before reading and limit duration data to configured bounds; no unsafe Rust

# Errors

Missing or revoked duration evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for duration

# Testing

**Proposed; NotRun.** After new published edition original quote retaining10 stays unchanged
