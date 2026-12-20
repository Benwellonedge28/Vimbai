<!-- Reconcile exact native and account scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact difference or mismatch.

# Does not own

This file does not own External provider actions, funding or payment approval, and journal mutation.

# Invariants

Equal totals with different scope/currency cannot match.

# Integration

~~~text
Two independently scoped balance observations
   ↓
Reconcile exact native and account scope
   ↓
Authorized administrative and evidence consumers
~~~

# Scalability

Bound and page scoped source evidence at fixed cuts.

# Determinism

Freeze policy and method edition, native units, and authoritative source keys.

# Resource safety

Missing proof is not zero and cannot qualify a protected action.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry exact source references and explicitly distinguish advisory and observed classes.

# Testing

**Proposed; NotRun.** Equal totals with different currency and fiscal-year associations fail qualification. Existing readers remain active until reviewed scoped mappings reconcile.
