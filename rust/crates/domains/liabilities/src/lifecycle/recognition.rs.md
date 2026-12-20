<!-- Require authoritative recognition outcome; planned design only, no implementation claimed. -->

# Ownership

This file owns require authoritative recognition outcome for AssessmentRef and AccountingDecision.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

No recognition via absent probable flag default

# Integration

~~~text
Scoped AssessmentRef and AccountingDecision
   ↓
Require authoritative recognition outcome
   ↓
Authorized recognition view
~~~

# Scalability

Index scoped recognition and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous recognition unchanged.

# Serialization

Versioned scope, AssessmentRef and AccountingDecision, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Legacy estimated USD80 remains readable but candidate transition blocked.
