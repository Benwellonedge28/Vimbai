<!-- Record receiving request acknowledgement separately; planned design only, no implementation claimed. -->

# Ownership

This file owns record receiving request acknowledgement separately for DestinationScheme, TransferOpId and evidence kind.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Acknowledged request not accepted transfer

# Integration

~~~text
Scoped DestinationScheme, TransferOpId and evidence kind
   ↓
Record receiving request acknowledgement separately
   ↓
Authorized transfer in review
~~~

# Scalability

Index scoped transfer in at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing transfer in and history.

# Serialization

Versioned scope, DestinationScheme, TransferOpId and evidence kind, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** USD500 approved remains pending.
