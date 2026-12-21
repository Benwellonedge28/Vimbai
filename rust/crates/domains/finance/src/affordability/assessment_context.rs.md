<!-- Scope assessments to actual Book; planned design only, no implementation claimed. -->

# Ownership

This file owns Verified scope or refusal.

# Does not own

This file does not own External provider actions, funding or payment approval, and journal mutation.

# Invariants

Display nickname cannot resolve ownership.

# Integration

~~~text
Stable Book and subject references
   ↓
Scope assessments to actual Book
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

**Proposed; NotRun.** Two Books share an account nickname; importing a plan with the wrong original ID fails rather than remapping by name.
