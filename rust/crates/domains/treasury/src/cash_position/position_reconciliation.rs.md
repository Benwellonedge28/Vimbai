<!-- Qualify whole position only with covered accounts; planned design only, no implementation claimed. -->

# Ownership

This file owns Complete or partial status.

# Does not own

This file does not own External provider actions, funding or payment approval, and journal mutation.

# Invariants

Unverified observation cannot qualify all availability.

# Integration

~~~text
Expected coverage and independent readbacks
   ↓
Qualify whole position only with covered accounts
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

**Proposed; NotRun.** A position view with one unverified bank balance shows partial coverage. The report remains incomplete and cannot trigger movement or be counted as available liquidity.
