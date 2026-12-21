<!-- Read threshold qualification separately from acknowledgments; planned design only, no implementation claimed. -->

# Ownership

This file owns read threshold qualification separately from acknowledgments for TransferScope, PolicyEdition and EvidenceStatus.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Eligibility check cannot confirm receiver agreement

# Integration

~~~text
Scoped TransferScope, PolicyEdition and EvidenceStatus
   ↓
Read threshold qualification separately from acknowledgments
   ↓
Authorized transfer eligibility review
~~~

# Scalability

Index scoped transfer eligibility at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing transfer eligibility and history.

# Serialization

Versioned scope, TransferScope, PolicyEdition and EvidenceStatus, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Approved input with request ack still pending.
