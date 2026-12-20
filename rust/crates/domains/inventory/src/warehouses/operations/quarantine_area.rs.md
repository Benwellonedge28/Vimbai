<!-- Separate arrived inventory from eligible stock; planned design only, no implementation claimed. -->

# Ownership

This file owns separate arrived inventory from eligible stock for ArrivedLotRef and accepted or held disposition.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Held administrative position never increases accepted quantity

# Integration

~~~text
Scoped ArrivedLotRef and accepted or held disposition
   ↓
Separate arrived inventory from eligible stock
   ↓
Authorized quarantine area view
~~~

# Scalability

Index by scoped quarantine area key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for quarantine area.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, ArrivedLotRef and accepted or held disposition, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Eight arrive and seven accepted; hold remainder one.
