<!-- Reconstruct historical report under current audience scope; planned design only, no implementation claimed. -->

# Ownership

This file owns reconstruct historical report under current audience scope for ReportId, original cut and updated recipient authority.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Historical approval retained but does not leak report now

# Integration

~~~text
Scoped ReportId, original cut and updated recipient authority
   ↓
Reconstruct historical report under current audience scope
   ↓
Authorized report reconstruction view
~~~

# Scalability

Read scoped report reconstruction by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding report reconstruction state.

# Serialization

Versioned scope, ReportId, original cut and updated recipient authority, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Revoked user cannot see metadata of reconstructed artifact.
