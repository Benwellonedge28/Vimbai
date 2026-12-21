<!-- Preserve authoritative refusal; planned design only, no implementation claimed. -->

# Ownership

This file owns Rejected request outcome.

# Does not own

This file does not own Reapproval or payment.

# Invariants

Refusal for wrong revision remains bound to that intent; current revision requires separate decision.

# Integration

~~~text
Accounting refusal
   ↓
Preserve authoritative refusal
   ↓
AP reviewer
~~~

# Scalability

Page scoped refusals.

# Determinism

Pin request digest.

# Resource safety

No generic success on rejection.

# Errors

StaleApproval.

# Serialization

Rejected intent and reason.

# Testing

**Proposed; NotRun.** R2 cannot use R1 approval or initiate money movement.
