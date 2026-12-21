<!-- Attach approved liability basis extent; planned design only, no implementation claimed. -->

# Ownership

This file owns attach approved liability basis extent for SourceMeasurement and attributable portion evidence.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Asset, liability and committed effect are different qualifications

# Integration

~~~text
Scoped SourceMeasurement and attributable portion evidence
   ↓
Attach approved liability basis extent
   ↓
Authorized measurement basis view
~~~

# Scalability

Index scoped measurement basis and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous measurement basis unchanged.

# Serialization

Versioned scope, SourceMeasurement and attributable portion evidence, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** USD300 proposed on basis USD1000 yields candidate USD700 only.
