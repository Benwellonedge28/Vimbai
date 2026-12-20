<!-- Preserve historic amortization basis on incremental run; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve historic amortization basis on incremental run for PriorCut, approved schedule and remaining basis.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Use exact amounts and never post automatically

# Integration

~~~text
Scoped PriorCut, approved schedule and remaining basis
   ↓
Preserve historic amortization basis on incremental run
   ↓
Authorized incremental view
~~~

# Scalability

Page scoped incremental with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior incremental and scoped history.

# Serialization

Versioned scope, PriorCut, approved schedule and remaining basis, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** Previously issued cut preserved after successor schedule.
