<!-- Keep validated principal separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep validated principal separate for PrincipalBasis and admission receipt.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Eligible charges never modify principal by themselves

# Integration

~~~text
Scoped PrincipalBasis and admission receipt
   ↓
Keep validated principal separate
   ↓
Authorized principal view
~~~

# Scalability

Index scoped principal and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous principal unchanged.

# Serialization

Versioned scope, PrincipalBasis and admission receipt, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Only approved USD200 principal split reduces USD1000 to USD800.
