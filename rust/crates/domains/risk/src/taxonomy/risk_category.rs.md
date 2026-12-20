<!-- Keep category identifier separate from threshold; planned design only, no implementation claimed. -->

# Ownership

This file owns keep category identifier separate from threshold for RiskCategoryId, policy ref and scope.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Same category name not same limit

# Integration

~~~text
Scoped RiskCategoryId, policy ref and scope
   ↓
Keep category identifier separate from threshold
   ↓
Authorized risk category review
~~~

# Scalability

Index scoped risk category at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing risk category and history.

# Serialization

Versioned scope, RiskCategoryId, policy ref and scope, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Other Book's threshold never used.
