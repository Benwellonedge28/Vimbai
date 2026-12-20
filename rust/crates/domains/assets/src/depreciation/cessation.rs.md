<!-- Separate schedule endpoint and retirement; planned design only, no implementation claimed. -->

# Ownership

This file owns separate schedule endpoint and retirement for ScheduleEnd, residual target and approved cessation reason.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Reaching residual cannot retire or derecognize

# Integration

~~~text
Scoped ScheduleEnd, residual target and approved cessation reason
   ↓
Separate schedule endpoint and retirement
   ↓
Authorized cessation view
~~~

# Scalability

Page scoped cessation with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior cessation and scoped history.

# Serialization

Versioned scope, ScheduleEnd, residual target and approved cessation reason, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** USD100 closing balance leaves operational retirement unchanged.
