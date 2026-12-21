<!-- Authority context; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind authorization evidence to proposed revision.

# Does not own

This file does not own Policy decisions or grant lifecycle.

# Invariants

An approval for quantity four cannot authorize quantity five

# Integration

~~~text
Access Control and Workflow proof references
   ↓
Authority context
   ↓
Order admission
~~~

# Scalability

Cache only bounded immutable proofs with live checks

# Determinism

Bind scope, action and revision before use

# Resource safety

Never log raw authority credentials

# Errors

Stale approval before business effect

# Serialization

Approval ID, revision and expiry

# Testing

**Proposed; NotRun.** Race proof revocation against commit
