<!-- Sales contract: order revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Manage expected-version order terms.

# Does not own

This file does not own Revision of previously committed owner facts.

# Invariants

A new revision cancels no accepted line by inference

# Integration

~~~text
Order edit intent and prior revision
   ↓
Sales contract: order revision
   ↓
Approval and fulfilment
~~~

# Scalability

Efficient update of changed lines

# Determinism

Historical reads use prior version

# Resource safety

No write after stale fence

# Errors

Expected revision mismatch

# Serialization

Order revision and immutable changed fields

# Testing

**Proposed; NotRun.** Quantity five in successor never modifies prior quantity four
