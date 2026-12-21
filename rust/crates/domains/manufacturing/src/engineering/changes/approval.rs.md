<!-- Bind approval to exact change content; planned design only, no implementation claimed. -->

# Ownership

This file owns bind approval to exact change content for DecisionId, approved digest and authority revision.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Approval covers only revisions and scope in evidence

# Integration

~~~text
Scoped DecisionId, approved digest and authority revision
   ↓
Bind approval to exact change content
   ↓
Authorized approval view
~~~

# Scalability

Index by scoped approval key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for approval.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, DecisionId, approved digest and authority revision, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Changing site after approval blocks release.
