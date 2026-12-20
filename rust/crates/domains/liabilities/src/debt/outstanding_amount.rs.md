<!-- Read remaining amounts by component; planned design only, no implementation claimed. -->

# Ownership

This file owns read remaining amounts by component for DebtCut, principal and charges coverage evidence.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Observed cash without allocation is not an applied reduction

# Integration

~~~text
Scoped DebtCut, principal and charges coverage evidence
   ↓
Read remaining amounts by component
   ↓
Authorized outstanding amount view
~~~

# Scalability

Index scoped outstanding amount and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous outstanding amount unchanged.

# Serialization

Versioned scope, DebtCut, principal and charges coverage evidence, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** After allocation derive USD800 principal and USD30 charges.
