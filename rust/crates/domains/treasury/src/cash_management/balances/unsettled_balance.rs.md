<!-- Show pending settlement without awarding headroom; planned design only, no implementation claimed. -->

# Ownership

This file owns Separate unsettled amount.

# Does not own

This file does not own Carrying out financial activity, external communications, or altering authority or evidence.

# Invariants

Do not count funds received by label.

# Integration

~~~text
Observed pending scope and optional owner proof
   ↓
Show pending settlement without awarding headroom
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

**Proposed; NotRun.** USD 100 available, EUR 100 restricted and USD 50 expected remain distinct. A pooled total or an internal status marked completed cannot report funds transferred or available.
