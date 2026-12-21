<!-- Show bound scope versus visible quotations; planned design only, no implementation claimed. -->

# Ownership

This file owns show bound scope versus visible quotations for QuoteRef, BoundPolicyEvidence and LimitStatus.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Quote never confirms coverage

# Integration

~~~text
Scoped QuoteRef, BoundPolicyEvidence and LimitStatus
   ↓
Show bound scope versus visible quotations
   ↓
Authorized coverage report review
~~~

# Scalability

Index scoped coverage report at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing coverage report and history.

# Serialization

Versioned scope, QuoteRef, BoundPolicyEvidence and LimitStatus, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Explicit zero displayed distinct from missing.
