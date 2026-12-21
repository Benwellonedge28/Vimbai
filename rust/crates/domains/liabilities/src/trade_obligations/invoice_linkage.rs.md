<!-- Link invoice against original matching obligation; planned design only, no implementation claimed. -->

# Ownership

This file owns link invoice against original matching obligation for OriginalObligationId, invoice evidence and allocated amount.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Same invoice replay or wrong supplier must not increase open value

# Integration

~~~text
Scoped OriginalObligationId, invoice evidence and allocated amount
   ↓
Link invoice against original matching obligation
   ↓
Authorized invoice linkage view
~~~

# Scalability

Index scoped invoice linkage and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous invoice linkage unchanged.

# Serialization

Versioned scope, OriginalObligationId, invoice evidence and allocated amount, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** USD80 of USD100 services leaves USD20 unbilled.
