<!-- Track expected receipt without promoting to actual; planned design only, no implementation claimed. -->

# Ownership

This file owns track expected receipt without promoting to actual for PORef, order quantity and shipment identity.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Expected quantity may differ from arrived and accepted

# Integration

~~~text
Scoped PORef, order quantity and shipment identity
   ↓
Track expected receipt without promoting to actual
   ↓
Authorized expected receipt view
~~~

# Scalability

Index by scoped expected receipt key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for expected receipt.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, PORef, order quantity and shipment identity, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Ten expected, nine shipped, eight arrived and seven accepted stay distinct.
