<!-- Distinguish adjudication policy and settlement evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish adjudication policy and settlement evidence for ClaimsRuleRev, approved maximum and cash proof.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Approved result cannot count as received

# Integration

~~~text
Scoped ClaimsRuleRev, approved maximum and cash proof
   ↓
Distinguish adjudication policy and settlement evidence
   ↓
Authorized claims policy review
~~~

# Scalability

Index scoped claims policy at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing claims policy and history.

# Serialization

Versioned scope, ClaimsRuleRev, approved maximum and cash proof, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** 80 approved with no receipt stays 0 observed.
