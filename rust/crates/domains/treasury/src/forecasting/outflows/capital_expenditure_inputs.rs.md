<!-- Keep projected capex separate from commitment; planned design only, no implementation claimed. -->

# Ownership

This file owns Native future assumptions and actual roles.

# Does not own

This file does not own External provider actions, funding or payment approval, and journal mutation.

# Invariants

Do not create project spend or debit.

# Integration

~~~text
Approved capex scenario and real commitments if present
   ↓
Keep projected capex separate from commitment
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

**Proposed; NotRun.** A USD 20 expected inflow does not increase qualified current cash. A model may forecast the additional USD 20 while maintaining observation and confidence evidence separately.
