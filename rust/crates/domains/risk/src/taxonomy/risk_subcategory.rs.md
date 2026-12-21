<!-- Version subcategory hierarchy for scoped assessment; planned design only, no implementation claimed. -->

# Ownership

This file owns version subcategory hierarchy for scoped assessment for SubcategoryId, parent and effective cut.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Taxonomy hierarchy does not grant broader scope

# Integration

~~~text
Scoped SubcategoryId, parent and effective cut
   ↓
Version subcategory hierarchy for scoped assessment
   ↓
Authorized risk subcategory review
~~~

# Scalability

Index scoped risk subcategory at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing risk subcategory and history.

# Serialization

Versioned scope, SubcategoryId, parent and effective cut, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Identical exposures resolve authorized Book category only.
