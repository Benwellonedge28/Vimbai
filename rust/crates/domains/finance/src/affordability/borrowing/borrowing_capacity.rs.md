<!-- Model borrowing headroom without authorizing it; planned design only, no implementation claimed. -->

# Ownership

This file owns Advisory capacity or incomplete.

# Does not own

This file does not own External provider actions, funding or payment approval, and journal mutation.

# Invariants

Include known obligations; exclude forecast from verified free capacity.

# Integration

~~~text
Existing debt obligations and covered resources
   ↓
Model borrowing headroom without authorizing it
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

**Proposed; NotRun.** USD100 verified, USD40 already committed and USD50 forecast income yields USD60 verified uncommitted, not USD110.
