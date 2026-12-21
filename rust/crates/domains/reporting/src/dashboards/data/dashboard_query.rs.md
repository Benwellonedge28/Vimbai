<!-- Snapshot-bound dashboard query; planned design only, no implementation claimed. -->

# Ownership

This file owns scope-bound dashboard query pagination and completeness.

# Does not own

This file does not own authoritative analytics computations or sharing grants.

# Invariants

Pin filters, scope and immutable snapshot; reject cursor drift and preserve partial results.

# Integration

~~~text
Structured dashboard request and qualified data
   ↓
Snapshot-bound dashboard query
   ↓
Widget renderer
~~~

# Scalability

Page all eligible matches without fixed business count.

# Determinism

Stable order yields same result across page sizes.

# Resource safety

Check scope before paging and use bounded buffers.

# Errors

StaleCursor and IncompleteTraversal differ.

# Serialization

Persist snapshot, filter ref, continuation and outcome.

# Testing

**Proposed; NotRun.** A full view of 501 authorized matches shows 501; one failed page stays partial.
