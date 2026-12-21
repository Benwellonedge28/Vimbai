<!-- Freeze context source cuts for comparisons; planned design only, no implementation claimed. -->

# Ownership

This file owns Freeze context source cuts for comparisons.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Missing source period cannot be filled from forecasts

# Integration

~~~text
Owner period facts and scope refs
   ↓
Freeze context source cuts for comparisons
   ↓
Reporting projection
~~~

# Scalability

Index or page the scoped reference_snapshot evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing reference_snapshot

# Resource safety

Enforce permission before reading and limit reference_snapshot data to configured bounds; no unsafe Rust

# Errors

Missing or revoked reference_snapshot evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for reference_snapshot

# Testing

**Proposed; NotRun.** Actual60 with unverified period gap is incomplete
