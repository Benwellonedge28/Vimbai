<!-- Scope assessment context and thresholds; planned design only, no implementation claimed. -->

# Ownership

This file owns scope assessment context and thresholds for BookId, SubjectRef and approved policy cut.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Do not borrow another Book's threshold edition

# Integration

~~~text
Scoped BookId, SubjectRef and approved policy cut
   ↓
Scope assessment context and thresholds
   ↓
Authorized assessment context view
~~~

# Scalability

Read scoped assessment context by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding assessment context state.

# Serialization

Versioned scope, BookId, SubjectRef and approved policy cut, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Same exposure paired with own Book policy only.
