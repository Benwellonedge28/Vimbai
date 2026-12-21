<!-- Compute versioned amortized cost candidate; planned design only, no implementation claimed. -->

# Ownership

This file owns compute versioned amortized cost candidate for ContractualAmountRefs, rate basis and irregular schedule.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

No invented monthly dates or automatic posting

# Integration

~~~text
Scoped ContractualAmountRefs, rate basis and irregular schedule
   ↓
Compute versioned amortized cost candidate
   ↓
Authorized amortized cost view
~~~

# Scalability

Index scoped amortized cost and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous amortized cost unchanged.

# Serialization

Versioned scope, ContractualAmountRefs, rate basis and irregular schedule, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Three approved installments sum exactly USD1000 on original dates.
