<!-- Keep operational timing metrics away from financial proof; planned design only, no implementation claimed. -->

# Ownership

This file owns keep operational timing metrics away from financial proof for TimingCut, measured observations and report approval.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Do not infer Ledger receipt from published totals

# Integration

~~~text
Scoped TimingCut, measured observations and report approval
   ↓
Keep operational timing metrics away from financial proof
   ↓
Authorized operational performance report review
~~~

# Scalability

Index scoped operational performance report at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing operational performance report and history.

# Serialization

Versioned scope, TimingCut, measured observations and report approval, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Approved metrics may coexist with missing Ledger outcome.
