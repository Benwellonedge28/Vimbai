<!-- Validate scoped eligibility for receipt application preview; planned design only, no implementation claimed. -->

# Ownership

This file owns validate scoped eligibility for receipt application preview for RuleVersion, approved amount and eligible external receipt.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Do not execute transfers or infer outstanding cleared

# Integration

~~~text
Scoped RuleVersion, approved amount and eligible external receipt
   ↓
Validate scoped eligibility for receipt application preview
   ↓
Authorized settlement policy review
~~~

# Scalability

Index scoped settlement policy at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing settlement policy and history.

# Serialization

Versioned scope, RuleVersion, approved amount and eligible external receipt, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** 30 independently received against 80 leaves50.
