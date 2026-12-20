<!-- Compare exact holder links in historical register view; planned design only, no implementation claimed. -->

# Ownership

This file owns compare exact holder links in historical register view for PolicyCut, holder map and idempotent decision refs.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Equal counts cannot mask identity swaps

# Integration

~~~text
Scoped PolicyCut, holder map and idempotent decision refs
   ↓
Compare exact holder links in historical register view
   ↓
Authorized policy register report review
~~~

# Scalability

Index scoped policy register report at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing policy register report and history.

# Serialization

Versioned scope, PolicyCut, holder map and idempotent decision refs, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Changed beneficiaries block report certification.
