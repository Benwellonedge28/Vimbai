<!-- Expose cross-device conflicts without last-write-wins; planned design only, no implementation claimed. -->

# Ownership

This file owns expose cross-device conflicts without last-write-wins for OfflineIntent, owner version and qualified conflicting facts.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Conflicts cannot rewrite old reports or permit retries under new ID

# Integration

~~~text
Scoped OfflineIntent, owner version and qualified conflicting facts
   ↓
Expose cross-device conflicts without last-write-wins
   ↓
Authorized conflict resolution rules review
~~~

# Scalability

Page scoped conflict resolution rules under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous conflict resolution rules unchanged.

# Serialization

Versioned scope, OfflineIntent, owner version and qualified conflicting facts, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Revoked operation remains provisional.
