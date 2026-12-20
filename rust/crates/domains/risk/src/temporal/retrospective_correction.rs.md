<!-- Append restated risk corrections immutably; planned design only, no implementation claimed. -->

# Ownership

This file owns append restated risk corrections immutably for CorrectionOpId, original cut and successor evidence.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Replay returns original effect once, old view retained

# Integration

~~~text
Scoped CorrectionOpId, original cut and successor evidence
   ↓
Append restated risk corrections immutably
   ↓
Authorized retrospective correction review
~~~

# Scalability

Index scoped retrospective correction at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing retrospective correction and history.

# Serialization

Versioned scope, CorrectionOpId, original cut and successor evidence, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Lost acknowledgment preserves original treatment record.
