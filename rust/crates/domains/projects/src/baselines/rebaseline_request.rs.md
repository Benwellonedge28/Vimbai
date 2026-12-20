<!-- Guarded rebaseline proposal; planned design only, no implementation claimed. -->

# Ownership

This file owns candidate amendments to approved baseline pointer.

# Does not own

This file does not own project approval or finance effects.

# Invariants

A remains historical; B may not supersede a different current edition without renewed review.

# Integration

~~~text
Current baseline receipt and candidate B
   ↓
Guarded rebaseline proposal
   ↓
Baseline owner
~~~

# Scalability

Serialize per project pointer.

# Determinism

Pin old/new revisions and original operation.

# Resource safety

No pointer write from stale proposals.

# Errors

StaleBase and ApprovalMissing.

# Serialization

Store proposal digest and expected baseline ID.

# Testing

**Proposed; NotRun.** Race approvals; only one active pointer and original A unchanged.
