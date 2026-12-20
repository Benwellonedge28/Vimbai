<!-- Version procurement policy; planned design only, no implementation claimed. -->

# Ownership

This file owns Pin governing policy edition for each admitted transition.

# Does not own

This file does not own Policy authoring or grants.

# Invariants

An amended order cannot reuse approval against older governing revision

# Integration

~~~text
Versioned policy register
   ↓
Version procurement policy
   ↓
Purchase authority gate
~~~

# Scalability

Cache immutable versions by Book

# Determinism

Edition chosen at recorded evaluation cut

# Resource safety

Never cache a live permit as policy data

# Errors

Unsupported revision distinct from denied

# Serialization

Policy ID and exact revision

# Testing

**Proposed; NotRun.** Approve R1; reject changed R2 with old evidence
