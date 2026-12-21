<!-- Version immutable equity register entries; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped per-class registered unit entries.

# Does not own

This file does not own cash receipt authority or legal adjudication.

# Invariants

Append committed entries with stable row ID; retain previously issued snapshots

# Integration

~~~text
Issuer register command
   ↓
Version immutable equity register entries
   ↓
Class and holder position queries
~~~

# Scalability

Read by scoped edition and entry ID

# Determinism

Stable recorded ordering and qualified digest

# Resource safety

Do not reuse entry across unrelated issuer

# Errors

DuplicateEntryConflict

# Serialization

RegisterEntryId, issuer, class, holder, units, edition

# Testing

**Proposed; NotRun.** Confirmed 60 creates one register entry and no cash state.
