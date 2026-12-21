<!-- Segment-aware termination evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns qualifying scoped effective termination and survivors.

# Does not own

This file does not own extinguishing unrelated obligations or disputed balances.

# Invariants

Specific authorized segment ends only at recorded effective time; survival and dispute lines retain independent state

# Integration

~~~text
Termination decision and agreement revision
   ↓
Segment-aware termination evidence
   ↓
Lifecycle consumer and history
~~~

# Scalability

scan named scope without full portfolio rewrite

# Determinism

pin effective instant and surviving obligation IDs

# Resource safety

reject ambiguous segment/edition before changing pointer

# Errors

SegmentUnresolved, StaleEdition

# Serialization

termination effect separate from expiry and survivor state

# Testing

**Proposed; NotRun.** Tomorrow-effective segment termination leaves warranty and dispute separately open.
