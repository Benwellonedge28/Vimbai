<!-- Legacy issuer and share class parity; planned design only, no implementation claimed. -->

# Ownership

This file owns checking exact scoped register links before activation.

# Does not own

This file does not own merging identities by label or writing new effects.

# Invariants

Equal counts and unit totals do not excuse wrong issuer/class associations; legacy readings remain accessible while pending.

# Integration

~~~text
Original and staged manifests with approved mappings
   ↓
Legacy issuer and share class parity
   ↓
Ownership migration readiness
~~~

# Scalability

Stream ordered scoped relations and page mismatches.

# Determinism

Freeze original and staged version IDs and mapping.

# Resource safety

No source writes or activation on unqualified evidence.

# Errors

IssuerMismatch and MappingIncomplete differ.

# Serialization

Store exact original and staged identity, qualified mapping and status.

# Testing

**Proposed; NotRun.** Retain exact totals but attach one class to wrong issuer; activation blocks.
