<!-- Link planning successor and predecessor; planned design only, no implementation claimed. -->

# Ownership

This file owns link planning successor and predecessor for OriginalPlan, successor edition and change evidence.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Supersession does not imply all current jobs adopted revision

# Integration

~~~text
Scoped OriginalPlan, successor edition and change evidence
   ↓
Link planning successor and predecessor
   ↓
Authorized supersession view
~~~

# Scalability

Index by scoped supersession key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for supersession.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, OriginalPlan, successor edition and change evidence, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Open V1 orders remain explicitly V1 until reviewed.
