<!-- Resolve exact policy for claim query; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve exact policy for claim query for ClaimId, PolicyRef and authorized Book.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Unrelated policy ID may not be read or linked

# Integration

~~~text
Scoped ClaimId, PolicyRef and authorized Book
   ↓
Resolve exact policy for claim query
   ↓
Authorized policy resolution view
~~~

# Scalability

Read scoped policy resolution by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding policy resolution state.

# Serialization

Versioned scope, ClaimId, PolicyRef and authorized Book, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Foreign Book ref returns scope-safe refusal.
