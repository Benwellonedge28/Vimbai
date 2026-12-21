<!-- Review exception scoped to qualifying evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns review exception scoped to qualifying evidence for ExceptionRef, conflicting source reports and designated owner.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Exception document cannot remove conflicting facts without resolution

# Integration

~~~text
Scoped ExceptionRef, conflicting source reports and designated owner
   ↓
Review exception scoped to qualifying evidence
   ↓
Authorized exception policy review
~~~

# Scalability

Index scoped exception policy at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing exception policy and history.

# Serialization

Versioned scope, ExceptionRef, conflicting source reports and designated owner, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Opposite threshold observations remain recorded and unresolved.
