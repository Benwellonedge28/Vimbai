<!-- Preserve recorded-order evidence through retries; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve recorded-order evidence through retries for DecisionOpId and original sequence at scope.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Late response cannot create new sequence

# Integration

~~~text
Scoped DecisionOpId and original sequence at scope
   ↓
Preserve recorded-order evidence through retries
   ↓
Authorized recorded time review
~~~

# Scalability

Index scoped recorded time at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing recorded time and history.

# Serialization

Versioned scope, DecisionOpId and original sequence at scope, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Lost reply returns exact original decision cut.
