<!-- Read transferable estimate without asserting execution; planned design only, no implementation claimed. -->

# Ownership

This file owns read transferable estimate without asserting execution for MemberCut, exact eligible position and transfer status.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Candidate value not authorization or settled cash

# Integration

~~~text
Scoped MemberCut, exact eligible position and transfer status
   ↓
Read transferable estimate without asserting execution
   ↓
Authorized transferable position view
~~~

# Scalability

Read scoped transferable position by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding transferable position state.

# Serialization

Versioned scope, MemberCut, exact eligible position and transfer status, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** USD500 acknowledged leaves balance unchanged.
