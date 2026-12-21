<!-- Flag cycles in planning references; planned design only, no implementation claimed. -->

# Ownership

This file owns flag cycles in planning references for Approved GraphCut and traversal budget.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Cycle or unresolved frontier blocks release qualification

# Integration

~~~text
Scoped Approved GraphCut and traversal budget
   ↓
Flag cycles in planning references
   ↓
Authorized cycle detection view
~~~

# Scalability

Index by scoped cycle detection key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for cycle detection.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, Approved GraphCut and traversal budget, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Circular candidate is labeled invalid without changing V1.
