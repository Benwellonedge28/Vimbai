<!-- Maintain linked prior allocation history; planned design only, no implementation claimed. -->

# Ownership

This file owns maintain linked prior allocation history for MemberId, OperationId and exact source identity.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Replay original allocation produces no second history effect

# Integration

~~~text
Scoped MemberId, OperationId and exact source identity
   ↓
Maintain linked prior allocation history
   ↓
Authorized contribution history view
~~~

# Scalability

Read scoped contribution history by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding contribution history state.

# Serialization

Versioned scope, MemberId, OperationId and exact source identity, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Lost reply returns prior allocation on matching digest.
