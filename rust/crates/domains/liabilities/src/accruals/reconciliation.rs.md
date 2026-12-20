<!-- Reconcile billed and unbilled components; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile billed and unbilled components for OriginalServiceRef and applied invoice edges.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

No summing full accrual plus applied invoice as independent liabilities

# Integration

~~~text
Scoped OriginalServiceRef and applied invoice edges
   ↓
Reconcile billed and unbilled components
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

Versioned scope, OriginalServiceRef and applied invoice edges, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** USD100 support decomposes into USD80 billed and USD20 unbilled.
