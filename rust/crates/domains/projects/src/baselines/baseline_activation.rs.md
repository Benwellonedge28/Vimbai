<!-- Atomic baseline activation; planned design only, no implementation claimed. -->

# Ownership

This file owns activation pointer for a qualified version.

# Does not own

This file does not own approving business scope.

# Invariants

An approved A and concurrent proposals can advance the pointer only once; stale proposals never adopt newest baseline implicitly.

# Integration

~~~text
Approved baseline and expected pointer
   ↓
Atomic baseline activation
   ↓
Project registry
~~~

# Scalability

Serialize only same project revision.

# Determinism

Pin candidate digest and approval edition.

# Resource safety

Retain losing proposals without effects.

# Errors

StalePointer, ApprovalMismatch.

# Serialization

Reference immutable predecessor and winning revision.

# Testing

**Proposed; NotRun.** Race two qualified pointers; one winner and A remains visible.
