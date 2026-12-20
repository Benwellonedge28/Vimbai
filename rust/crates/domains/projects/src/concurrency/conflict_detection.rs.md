<!-- Incompatible command race; planned design only, no implementation claimed. -->

# Ownership

This file owns detect conflicting project transitions.

# Does not own

This file does not own authorizing mitigation.

# Invariants

Two incompatible requests against same baseline cannot both change pointer.

# Integration

~~~text
Proposals and expected baseline
   ↓
Incompatible command race
   ↓
Project command owner
~~~

# Scalability

Partition revision fences.

# Determinism

Compare scoped baseline under atomic mutation.

# Resource safety

Preserve each proposal and deny stale effect.

# Errors

RevisionConflict.

# Serialization

Serialize both attempts with one winning receipt.

# Testing

**Proposed; NotRun.** Race incompatible commands; at most one advances pointer.
