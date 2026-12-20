<!-- Match stable custody and associated member references; planned design only, no implementation claimed. -->

# Ownership

This file owns match stable custody and associated member references for CustodyCut, MemberKey and receipt scope.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Amounts alone do not validate custody linkage

# Integration

~~~text
Scoped CustodyCut, MemberKey and receipt scope
   ↓
Match stable custody and associated member references
   ↓
Authorized custody reconciliation review
~~~

# Scalability

Index scoped custody reconciliation at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing custody reconciliation and history.

# Serialization

Versioned scope, CustodyCut, MemberKey and receipt scope, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Swapped balances prevent reconciliation pass.
