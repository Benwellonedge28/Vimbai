<!-- Require explicit refusal or failure proof; planned design only, no implementation claimed. -->

# Ownership

This file owns require explicit refusal or failure proof for TransferRef, owner response and outcome revision.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Unknown acknowledgement not proof of failure or completion

# Integration

~~~text
Scoped TransferRef, owner response and outcome revision
   ↓
Require explicit refusal or failure proof
   ↓
Authorized failed transfer review
~~~

# Scalability

Index scoped failed transfer at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing failed transfer and history.

# Serialization

Versioned scope, TransferRef, owner response and outcome revision, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Receiver ack without disposition remains unresolved.
