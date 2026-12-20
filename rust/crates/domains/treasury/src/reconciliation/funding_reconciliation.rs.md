<!-- Compare lender evidence to qualified internal view; planned design only, no implementation claimed. -->

# Ownership

This file owns Distinct exact limit/utilization discrepancy.

# Does not own

This file does not own External provider actions, funding or payment approval, and journal mutation.

# Invariants

Do not treat unused capacity as confirmed funds.

# Integration

~~~text
Approved limit and independently observed draws
   ↓
Compare lender evidence to qualified internal view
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

**Proposed; NotRun.** An approved USD 1,000 credit limit has verified draws of USD 200. Display limit and draws separately; unused notional capacity is not verified cash or a new borrowing authorization.
