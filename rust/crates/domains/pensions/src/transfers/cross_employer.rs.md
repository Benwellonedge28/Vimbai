<!-- Keep new employer distinct from member identity; planned design only, no implementation claimed. -->

# Ownership

This file owns keep new employer distinct from member identity for EmployerRefs, MemberMap and transfer cut.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Different employer mapping not matched by amount alone

# Integration

~~~text
Scoped EmployerRefs, MemberMap and transfer cut
   ↓
Keep new employer distinct from member identity
   ↓
Authorized cross employer review
~~~

# Scalability

Index scoped cross employer at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing cross employer and history.

# Serialization

Versioned scope, EmployerRefs, MemberMap and transfer cut, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Wrong member links fail even if totals agree.
