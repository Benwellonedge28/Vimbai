<!-- Distinguish proposed entitlement move from proof; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish proposed entitlement move from proof for EntitlementRef, destination acknowledgment and final receipt.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

No actual entitlement transfer from ack

# Integration

~~~text
Scoped EntitlementRef, destination acknowledgment and final receipt
   ↓
Distinguish proposed entitlement move from proof
   ↓
Authorized entitlement transfer review
~~~

# Scalability

Index scoped entitlement transfer at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing entitlement transfer and history.

# Serialization

Versioned scope, EntitlementRef, destination acknowledgment and final receipt, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** USD500 proposal not qualified.
