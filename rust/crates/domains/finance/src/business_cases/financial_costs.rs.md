<!-- Expose included and missing costs; planned design only, no implementation claimed. -->

# Ownership

This file owns Native cost components with uncertainty.

# Does not own

This file does not own External provider actions, funding or payment approval, and journal mutation.

# Invariants

Do not rank incomplete cost case as equal.

# Integration

~~~text
Whole lifecycle cost categories and qualified facts
   ↓
Expose included and missing costs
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

**Proposed; NotRun.** Two cases share a projected net value but only one includes full costs; the incomplete case stays provisional and is not ranked as equivalent.
