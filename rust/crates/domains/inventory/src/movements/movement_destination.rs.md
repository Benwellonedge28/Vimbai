<!-- Destination lot identity; planned design only, no implementation claimed. -->

# Ownership

This file owns target warehouse and lot mapping.

# Does not own

This file does not own data migration activation.

# Invariants

Equal warehouse totals cannot replace exact destination identity.

# Integration

~~~text
Approved mapping manifest
   ↓
Destination lot identity
   ↓
Cutover compare
~~~

# Scalability

Compare keyed streams rather than loading whole snapshots.

# Determinism

Canonical order by warehouse and lot ID.

# Resource safety

Reject missing or divergent mappings before cutover.

# Errors

DestinationMismatch, ScopeMismatch.

# Serialization

Include both origin and destination references.

# Testing

**Proposed; NotRun.** Swap warehouse lot IDs at identical quantities; target is not eligible.
