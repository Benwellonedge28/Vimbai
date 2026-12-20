<!-- Validate authorised ancestor scope exactly; planned design only, no implementation claimed. -->

# Ownership

This file owns validate authorised ancestor scope exactly for LimitTreeCut and stable parent refs.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Parent label not cross-Book permission

# Integration

~~~text
Scoped LimitTreeCut and stable parent refs
   ↓
Validate authorised ancestor scope exactly
   ↓
Authorized limit hierarchy review
~~~

# Scalability

Index scoped limit hierarchy at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing limit hierarchy and history.

# Serialization

Versioned scope, LimitTreeCut and stable parent refs, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Approvals never inherited from another Book.
