<!-- Provider sequence conflict tracking; planned design only, no implementation claimed. -->

# Ownership

This file owns classifying an observation replay against the original scoped provider sequence.

# Does not own

This file does not own price certification or trade execution.

# Invariants

Identical replay is stable; a changed payload using the same sequence is unresolved

# Integration

~~~text
Provider stream and immutable arrival records
   ↓
Provider sequence conflict tracking
   ↓
Observation qualification
~~~

# Scalability

Index prior sequences; bound active cache

# Determinism

Freeze provider, scope and epoch before comparing payload semantics

# Resource safety

Keep both evidence refs and do not publish conflict as accepted

# Errors

Gap, Conflict and PriorStateUnavailable differ

# Serialization

Scoped sequence and both observation refs for conflict

# Testing

**Proposed; NotRun.** One provider sequence with two different prices yields conflict and no second qualified revision.
