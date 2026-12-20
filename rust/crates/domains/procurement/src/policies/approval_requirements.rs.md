<!-- Bind approval; planned design only, no implementation claimed. -->

# Ownership

This file owns Declare decision requirements for each procurement action.

# Does not own

This file does not own Workflow decisions or grant assignment.

# Invariants

Request proof names scope, action and complete proposed revision

# Integration

~~~text
Workflow evidence
   ↓
Bind approval
   ↓
Order admission
~~~

# Scalability

Batch preflight by one scope

# Determinism

Resolve rule before comparing exact proof

# Resource safety

No secret credential fields persisted

# Errors

Stale proof distinct from missing

# Serialization

Policy ref, action, amount and intent revision

# Testing

**Proposed; NotRun.** R1 proof cannot admit changed price R2
