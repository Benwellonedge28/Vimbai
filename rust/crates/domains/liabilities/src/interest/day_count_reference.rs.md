<!-- Freeze approved day-count convention; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze approved day-count convention for ContractTerms, convention revision and dates.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Avoid rate calculations on undocumented monthly periods

# Integration

~~~text
Scoped ContractTerms, convention revision and dates
   ↓
Freeze approved day-count convention
   ↓
Authorized day count reference view
~~~

# Scalability

Index scoped day count reference and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous day count reference unchanged.

# Serialization

Versioned scope, ContractTerms, convention revision and dates, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Irregular dates preserve declared convention independent of Treasury display.
