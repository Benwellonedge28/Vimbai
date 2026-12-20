<!-- Observe time-qualified intraday evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Current intraday view, partial if stale.

# Does not own

This file does not own Carrying out financial activity, external communications, or altering authority or evidence.

# Invariants

No automating balance action.

# Integration

~~~text
Timestamped covered account observations
   ↓
Observe time-qualified intraday evidence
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

**Proposed; NotRun.** A position view with one unverified bank balance shows partial coverage. The report remains incomplete and cannot trigger movement or be counted as available liquidity.
