<!-- Keep conflicting source facts explicit; planned design only, no implementation claimed. -->

# Ownership

This file owns keep conflicting source facts explicit for SourceEvidenceSet, conflicting observations and designated authority.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Never infer payable from contradictory values

# Integration

~~~text
Scoped SourceEvidenceSet, conflicting observations and designated authority
   ↓
Keep conflicting source facts explicit
   ↓
Authorized evidence verification view
~~~

# Scalability

Read scoped evidence verification by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding evidence verification state.

# Serialization

Versioned scope, SourceEvidenceSet, conflicting observations and designated authority, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Two indicators straddling threshold remain unresolved.
