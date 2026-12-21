<!-- Verify exact historical member mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns verify exact historical member mapping for HistoricalCut, OriginalMemberId and owner evidence.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Same totals insufficient to prove matching people

# Integration

~~~text
Scoped HistoricalCut, OriginalMemberId and owner evidence
   ↓
Verify exact historical member mapping
   ↓
Authorized reconstruction review
~~~

# Scalability

Index scoped reconstruction at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing reconstruction and history.

# Serialization

Versioned scope, HistoricalCut, OriginalMemberId and owner evidence, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Swapped balances prevent reconstruction qualification.
