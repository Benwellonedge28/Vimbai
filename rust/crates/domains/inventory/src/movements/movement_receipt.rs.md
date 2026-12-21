<!-- Link receipt to exact quantity effect; planned design only, no implementation claimed. -->

# Ownership

This file owns link receipt to exact quantity effect for MovementId, recorded revision and input digest.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Receipt returns once per original admitted event

# Integration

~~~text
Scoped MovementId, recorded revision and input digest
   ↓
Link receipt to exact quantity effect
   ↓
Authorized movement receipt view
~~~

# Scalability

Index by scoped movement receipt key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for movement receipt.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, MovementId, recorded revision and input digest, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Changed retry payload does not change committed quantity.
