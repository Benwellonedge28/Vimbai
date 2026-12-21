<!-- Keep terminal obligations and recoveries distinct; planned design only, no implementation claimed. -->

# Ownership

This file owns Native terminal flow bridge or incomplete.

# Does not own

This file does not own External provider actions, funding or payment approval, and journal mutation.

# Invariants

No silent offset by omitted closing expenses.

# Integration

~~~text
Independently modeled final date components
   ↓
Keep terminal obligations and recoveries distinct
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
