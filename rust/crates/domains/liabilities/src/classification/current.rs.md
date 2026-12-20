<!-- Qualify current maturity classification; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify current maturity classification for TermsRevision, date cutoff and dated amount.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Reject assumptions from monthly legacy display

# Integration

~~~text
Scoped TermsRevision, date cutoff and dated amount
   ↓
Qualify current maturity classification
   ↓
Authorized current view
~~~

# Scalability

Index scoped current and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous current unchanged.

# Serialization

Versioned scope, TermsRevision, date cutoff and dated amount, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Irregular approved installments are selected by exact contract dates.
