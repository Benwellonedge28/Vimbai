<!-- Read immutable liability history; planned design only, no implementation claimed. -->

# Ownership

This file owns read immutable liability history for RecordedCut, liability ID and ordered revision refs.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Read previous cut without automatically replaying any settlement

# Integration

~~~text
Scoped RecordedCut, liability ID and ordered revision refs
   ↓
Read immutable liability history
   ↓
Authorized history view
~~~

# Scalability

Index scoped history and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous history unchanged.

# Serialization

Versioned scope, RecordedCut, liability ID and ordered revision refs, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Late correction remains absent from previously issued report.
