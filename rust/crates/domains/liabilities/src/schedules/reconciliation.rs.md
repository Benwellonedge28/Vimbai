<!-- Compare exact installment map to original term; planned design only, no implementation claimed. -->

# Ownership

This file owns compare exact installment map to original term for TermsCut and dated schedule positions.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Matching aggregate alone cannot hide reordered dates or foreign currencies

# Integration

~~~text
Scoped TermsCut and dated schedule positions
   ↓
Compare exact installment map to original term
   ↓
Authorized reconciliation view
~~~

# Scalability

Index scoped reconciliation and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous reconciliation unchanged.

# Serialization

Versioned scope, TermsCut and dated schedule positions, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** USD1000 total with changed installment dates fails result qualification.
