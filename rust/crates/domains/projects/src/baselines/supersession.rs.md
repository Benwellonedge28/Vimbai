<!-- Linked baseline supersession; planned design only, no implementation claimed. -->

# Ownership

This file owns record predecessor/successor history under approved transition.

# Does not own

This file does not own editing archived versions.

# Invariants

Only valid current approval advances pointer, original A remains historical.

# Integration

~~~text
Accepted successor and expected active predecessor
   ↓
Linked baseline supersession
   ↓
Baseline audit history
~~~

# Scalability

Partition by project scope.

# Determinism

Bind immutable chain refs from one authorized mutation.

# Resource safety

Do not publish stale successor.

# Errors

SupersessionConflict.

# Serialization

Store exact predecessor and successor refs.

# Testing

**Proposed; NotRun.** Duplicate competing attempt leaves one successor only.
