<!-- Require exact incremental cost and capacity; planned design only, no implementation claimed. -->

# Ownership

This file owns Advisory eligibility/comparison only.

# Does not own

This file does not own Carrying out financial activity, external communications, or altering authority or evidence.

# Invariants

No issuance of customer document or commitment.

# Integration

~~~text
Candidate order, available capacity and modeled costs
   ↓
Require exact incremental cost and capacity
   ↓
Authorized advisory and original record evidence consumers
~~~

# Scalability

Page only scoped original sources and fixed-cut model inputs.

# Determinism

Pin original Book, Money roles, source revision and policy basis.

# Resource safety

Unknowns remain explicit; no movement or irreversible effect from evidence reads.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry typed source references and distinct observed and hypothetical statuses.

# Testing

**Proposed; NotRun.** Two cases share a projected net value but only one includes full costs; the incomplete case stays provisional and is not ranked as equivalent.
