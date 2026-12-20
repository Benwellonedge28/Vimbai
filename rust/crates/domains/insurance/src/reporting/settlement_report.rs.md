<!-- Report independently observed partial coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns report independently observed partial coverage for ClaimId, decision, receipt and application cut.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

No payout or duplicate application through reporting

# Integration

~~~text
Scoped ClaimId, decision, receipt and application cut
   ↓
Report independently observed partial coverage
   ↓
Authorized settlement report review
~~~

# Scalability

Index scoped settlement report at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing settlement report and history.

# Serialization

Versioned scope, ClaimId, decision, receipt and application cut, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** 80 approved, 30 observed, 50 unresolved.
