<!-- Enforce explicit grant before releasing portfolio report; planned design only, no implementation claimed. -->

# Ownership

This file owns enforce explicit grant before releasing portfolio report for PortfolioScope, approval evidence and recipient status.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Prepared artifact cannot be published without approval

# Integration

~~~text
Scoped PortfolioScope, approval evidence and recipient status
   ↓
Enforce explicit grant before releasing portfolio report
   ↓
Authorized portfolio report review
~~~

# Scalability

Index scoped portfolio report at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing portfolio report and history.

# Serialization

Versioned scope, PortfolioScope, approval evidence and recipient status, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Unapproved aggregate output remains restricted.
