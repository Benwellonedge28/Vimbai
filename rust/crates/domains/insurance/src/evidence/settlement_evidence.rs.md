<!-- Qualify separately observed partial receipt refs; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify separately observed partial receipt refs for ReceiptId, claim scope and exact amount.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

No second allocation from duplicate evidence

# Integration

~~~text
Scoped ReceiptId, claim scope and exact amount
   ↓
Qualify separately observed partial receipt refs
   ↓
Authorized settlement evidence review
~~~

# Scalability

Index scoped settlement evidence at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing settlement evidence and history.

# Serialization

Versioned scope, ReceiptId, claim scope and exact amount, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** 30 receipt replay leaves same 50 open.
