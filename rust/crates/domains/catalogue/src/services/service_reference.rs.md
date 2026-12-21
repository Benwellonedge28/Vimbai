<!-- Carry version-qualified service reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry version-qualified service reference.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Unavailable edition cannot fall back to latest for historic quote

# Integration

~~~text
Service edition registry
   ↓
Carry version-qualified service reference
   ↓
Sales quote rendering
~~~

# Scalability

Index or page the scoped service_reference evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing service_reference

# Resource safety

Enforce permission before reading and limit service_reference data to configured bounds; no unsafe Rust

# Errors

Missing or revoked service_reference evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for service_reference

# Testing

**Proposed; NotRun.** Renaming service keeps old quote resolvable
