<!-- Preserve schedule exactness and legacy isolation; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve schedule exactness and legacy isolation for ScheduleEdition, opening basis and approved movements.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

No authoritative binary-float inputs or silent FX

# Integration

~~~text
Scoped ScheduleEdition, opening basis and approved movements
   ↓
Preserve schedule exactness and legacy isolation
   ↓
Authorized amortization schedule view
~~~

# Scalability

Index scoped amortization schedule and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous amortization schedule unchanged.

# Serialization

Versioned scope, ScheduleEdition, opening basis and approved movements, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** USD installments remain separate from unrelated ZWG exposure.
