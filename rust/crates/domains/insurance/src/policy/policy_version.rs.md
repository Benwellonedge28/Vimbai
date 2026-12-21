<!-- Freeze version history independently; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze version history independently for PolicyVersion, predecessor and price basis.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Repricing appends successor, not rewriting earlier quote

# Integration

~~~text
Scoped PolicyVersion, predecessor and price basis
   ↓
Freeze version history independently
   ↓
Authorized policy version view
~~~

# Scalability

Read scoped policy version by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding policy version state.

# Serialization

Versioned scope, PolicyVersion, predecessor and price basis, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Original USD100 quote remains visible.
