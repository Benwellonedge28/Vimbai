<!-- Evaluate threshold by exact Book policy; planned design only, no implementation claimed. -->

# Ownership

This file owns evaluate threshold by exact book policy for IndicatorCut, approved threshold and scope.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

No fallback to another Book's approved threshold

# Integration

~~~text
Scoped IndicatorCut, approved threshold and scope
   ↓
Evaluate threshold by exact Book policy
   ↓
Authorized indicator threshold view
~~~

# Scalability

Read scoped indicator threshold by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding indicator threshold state.

# Serialization

Versioned scope, IndicatorCut, approved threshold and scope, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Same reading maps to different per-Book limits.
