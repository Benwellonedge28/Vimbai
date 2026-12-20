<!-- Immutable baseline version identity; planned design only, no implementation claimed. -->

# Ownership

This file owns bind approved historical and current scoped version refs.

# Does not own

This file does not own applying stale changes on new baseline.

# Invariants

Approval of A historical remains after B active; pending B successor conflict must be reviewed.

# Integration

~~~text
Approved baseline receipt and immutable version record
   ↓
Immutable baseline version identity
   ↓
Baseline registry
~~~

# Scalability

Page per original project scope.

# Determinism

Pin effective and recorded revisions separately.

# Resource safety

No rewriting A or aliasing as B.

# Errors

BaselineVersionConflict.

# Serialization

Store original/current edition and proof separately.

# Testing

**Proposed; NotRun.** Race approvals and retain exactly one current pointer.
