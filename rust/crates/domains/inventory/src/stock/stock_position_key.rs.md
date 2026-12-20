<!-- Keep custody and ownership in the key; planned design only, no implementation claimed. -->

# Ownership

This file owns keep custody and ownership in the key for Book, item, location, owner and custodian.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Consigned stock cannot alias owned eligible balance

# Integration

~~~text
Scoped Book, item, location, owner and custodian
   ↓
Keep custody and ownership in the key
   ↓
Authorized stock position key view
~~~

# Scalability

Index by scoped stock position key key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for stock position key.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, Book, item, location, owner and custodian, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Three consigned units cannot satisfy owed reservation.
