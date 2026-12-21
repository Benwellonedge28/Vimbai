<!-- Expose published capability evidence independent of sellable count; planned design only, no implementation claimed. -->

# Ownership

This file owns Expose published capability evidence independent of sellable count.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

No promotion of stale quantities by active capability

# Integration

~~~text
Qualified capability and Inventory cut info
   ↓
Expose published capability evidence independent of sellable count
   ↓
Offering view
~~~

# Scalability

Index or page the scoped offering_capabilities evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing offering_capabilities

# Resource safety

Enforce permission before reading and limit offering_capabilities data to configured bounds; no unsafe Rust

# Errors

Missing or revoked offering_capabilities evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for offering_capabilities

# Testing

**Proposed; NotRun.** Active listing with stale ten stays quantity unknown
