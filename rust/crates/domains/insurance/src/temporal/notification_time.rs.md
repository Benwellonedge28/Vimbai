<!-- Separate source observation and notification cut; planned design only, no implementation claimed. -->

# Ownership

This file owns separate source observation and notification cut for NoticeRef, reported time and immutable receipt.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Response retry does not overwrite timestamp

# Integration

~~~text
Scoped NoticeRef, reported time and immutable receipt
   ↓
Separate source observation and notification cut
   ↓
Authorized notification time review
~~~

# Scalability

Index scoped notification time at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing notification time and history.

# Serialization

Versioned scope, NoticeRef, reported time and immutable receipt, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Lost response returns original reporting time.
