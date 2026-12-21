<!-- Unqualified historical simulation labels; planned design only, no implementation claimed. -->

# Ownership

This file owns retaining legacy completion separately from independently verified effects.

# Does not own

This file does not own replaying legacy work or posting.

# Invariants

Keep historical display but no applied outcome without owner evidence.

# Integration

~~~text
Historical simulation and evidence refs
   ↓
Unqualified historical simulation labels
   ↓
Compatibility reader
~~~

# Scalability

Stream records by original identity.

# Determinism

Pin migration and label interpretation editions.

# Resource safety

Do not backfill effects.

# Errors

NotDispatched and UnqualifiedLegacy are separate.

# Serialization

Keep original label, run identity and qualified state distinctly.

# Testing

**Proposed; NotRun.** A legacy simulation completed with no requests remains not dispatched.
