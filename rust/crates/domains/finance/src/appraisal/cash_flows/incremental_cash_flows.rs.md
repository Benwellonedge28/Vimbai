<!-- Trace incremental flows against explicit baseline; planned design only, no implementation claimed. -->

# Ownership

This file owns Typed relative difference.

# Does not own

This file does not own External provider actions, funding or payment approval, and journal mutation.

# Invariants

Do not compare unaligned cost definitions or dates.

# Integration

~~~text
Current policy baseline and complete project variant
   ↓
Trace incremental flows against explicit baseline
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
