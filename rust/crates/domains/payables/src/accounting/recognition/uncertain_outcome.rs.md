<!-- Keep original operation unresolved; planned design only, no implementation claimed. -->

# Ownership

This file owns Pending evidence state.

# Does not own

This file does not own Inferring abort or success.

# Invariants

Unknown blocks reenactment; resolve current authority by same original operation and digest.

# Integration

~~~text
Interrupted request
   ↓
Keep original operation unresolved
   ↓
Recovery
~~~

# Scalability

Bound polling by policy.

# Determinism

Pin operation identity.

# Resource safety

No new issue.

# Errors

OutcomeUnknown.

# Serialization

Original operation and lookup result.

# Testing

**Proposed; NotRun.** Lost allocation reply cannot duplicate one admitted receipt.
