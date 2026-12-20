<!-- Preserve original reporting cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve original reporting cutoff for EffectiveDate, RecordedCut and prior revision.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Backdated evidence produces prospective restated view only

# Integration

~~~text
Scoped EffectiveDate, RecordedCut and prior revision
   ↓
Preserve original reporting cutoff
   ↓
Authorized effective time view
~~~

# Scalability

Index scoped effective time and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous effective time unchanged.

# Serialization

Versioned scope, EffectiveDate, RecordedCut and prior revision, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Later backdated correction leaves issued report bytes intact.
