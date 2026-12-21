<!-- Read award terms separate from payment proof; planned design only, no implementation claimed. -->

# Ownership

This file owns read award terms separate from payment proof for AwardRuleRev, decision and observed receipt.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Rule eligibility does not execute payment

# Integration

~~~text
Scoped AwardRuleRev, decision and observed receipt
   ↓
Read award terms separate from payment proof
   ↓
Authorized benefits review
~~~

# Scalability

Index scoped benefits at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing benefits and history.

# Serialization

Versioned scope, AwardRuleRev, decision and observed receipt, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Approved60 observed40 remaining20.
