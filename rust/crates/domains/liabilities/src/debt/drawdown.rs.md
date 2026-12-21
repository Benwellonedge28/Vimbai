<!-- Record independently sourced principal facts; planned design only, no implementation claimed. -->

# Ownership

This file owns record independently sourced principal facts for DrawdownEvidence, scope and exact amount.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Facility capacity or projected cash cannot confirm actual movement

# Integration

~~~text
Scoped DrawdownEvidence, scope and exact amount
   ↓
Record independently sourced principal facts
   ↓
Authorized drawdown view
~~~

# Scalability

Page scoped drawdown with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior drawdown and scoped history.

# Serialization

Versioned scope, DrawdownEvidence, scope and exact amount, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** Observed payments never inflate principal basis without separate qualification.
