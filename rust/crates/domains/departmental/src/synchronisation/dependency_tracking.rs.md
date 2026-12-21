<!-- Hold causal gaps before watermark advance; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve observed but blocked service updates.

# Does not own

This file does not own applying a later event out of order.

# Invariants

19 before required 18 remains pending at watermark17, preserving 10 requested/7 delivered/6 accepted.

# Integration

~~~text
Scoped predecessor refs and event order evidence
   ↓
Hold causal gaps before watermark advance
   ↓
Sync admission view
~~~

# Scalability

Page covered checkpoint windows with explicit unresolved predecessors.

# Determinism

Pin stream epoch and checkpoint proof.

# Resource safety

No inferred contiguous coverage from latest counter.

# Errors

PredecessorMissing, SameSequenceConflict.

# Serialization

Retain event 19 and unchanged visible watermark.

# Testing

**Proposed; NotRun.** Fixture 19 then18 qualifies exact allowed order without duplicate apply.
