<!-- Separate ownership from custody; planned design only, no implementation claimed. -->

# Ownership

This file owns separate ownership from custody for LotRef, ownership evidence and recorded scope.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Physical visibility does not make stock eligible for owned reservation

# Integration

~~~text
Scoped LotRef, ownership evidence and recorded scope
   ↓
Separate ownership from custody
   ↓
Authorized ownership dimension view
~~~

# Scalability

Index by scoped ownership dimension key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for ownership dimension.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, LotRef, ownership evidence and recorded scope, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Three consigned cannot be included in ten owned balance.
