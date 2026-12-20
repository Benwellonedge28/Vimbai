<!-- Applicable delivery evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify original delivery record before aggregating.

# Does not own

This file does not own accepting by provider label.

# Invariants

Old service edition or incompatible unit cannot qualify otherwise same amounts.

# Integration

~~~text
Provider evidence and exact service request revision
   ↓
Applicable delivery evidence
   ↓
Delivery projection
~~~

# Scalability

Batch stable scoped evidence refs.

# Determinism

Verify date, beneficiary and exact unit.

# Resource safety

Keep unmatched source unchanged.

# Errors

InvalidEvidenceScope, UnitMismatch.

# Serialization

Record source ref, exact delivered count and qualification.

# Testing

**Proposed; NotRun.** Move proof to old rev and do not change 7 qualified.
