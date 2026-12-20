<!-- Stage verified partial application; planned design only, no implementation claimed. -->

# Ownership

This file owns stage verified partial application for ReceiptID and verified currency, principal/charges split.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Replay exact receipt resolves same outcome; no new financial execution

# Integration

~~~text
Scoped ReceiptID and verified currency, principal/charges split
   ↓
Stage verified partial application
   ↓
Authorized partial repayment view
~~~

# Scalability

Index scoped partial repayment and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous partial repayment unchanged.

# Serialization

Versioned scope, ReceiptID and verified currency, principal/charges split, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** USD240 applied once with USD800 principal outstanding.
