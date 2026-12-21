<!-- Publish qualified on-hand stock only; planned design only, no implementation claimed. -->

# Ownership

This file owns publish qualified on-hand stock only for PositionCut and independent acceptance receipt.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Ordered, dispatched and arrived quantities do not imply accepted stock

# Integration

~~~text
Scoped PositionCut and independent acceptance receipt
   ↓
Publish qualified on-hand stock only
   ↓
Authorized on hand view
~~~

# Scalability

Index by scoped on hand key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for on hand.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, PositionCut and independent acceptance receipt, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Ten ordered maps to seven accepted, not ten on hand.
