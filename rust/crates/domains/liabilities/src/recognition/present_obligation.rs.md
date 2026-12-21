<!-- Require evidence for present obligation candidate; planned design only, no implementation claimed. -->

# Ownership

This file owns require evidence for present obligation candidate for PresentObligationEvidence and policy cut.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Estimate or missing qualification cannot support recognized status

# Integration

~~~text
Scoped PresentObligationEvidence and policy cut
   ↓
Require evidence for present obligation candidate
   ↓
Authorized present obligation view
~~~

# Scalability

Index scoped present obligation and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous present obligation unchanged.

# Serialization

Versioned scope, PresentObligationEvidence and policy cut, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Missing qualifying evidence keeps explicit pending outcome.
