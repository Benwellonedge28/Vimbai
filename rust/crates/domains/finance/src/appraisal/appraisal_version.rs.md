<!-- Preserve reproducible appraisal editions; planned design only, no implementation claimed. -->

# Ownership

This file owns Immutable version history.

# Does not own

This file does not own External provider actions, funding or payment approval, and journal mutation.

# Invariants

Acknowledgment loss never duplicates saved revision.

# Integration

~~~text
Original assumptions and approved effective successor
   ↓
Preserve reproducible appraisal editions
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

**Proposed; NotRun.** Lose acknowledgement after a durable plan revision; resuming by operation ID returns the saved revision without adding a duplicate.
