<!-- Separate effective risk change and recorded receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns separate effective risk change and recorded receipt for IssueRef, effective date and immutable recorded sequence.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Replay only looks up authoritative outcome

# Integration

~~~text
Scoped IssueRef, effective date and immutable recorded sequence
   ↓
Separate effective risk change and recorded receipt
   ↓
Authorized effective time review
~~~

# Scalability

Index scoped effective time at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing effective time and history.

# Serialization

Versioned scope, IssueRef, effective date and immutable recorded sequence, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Lost acknowledgment returns prior evidence once.
