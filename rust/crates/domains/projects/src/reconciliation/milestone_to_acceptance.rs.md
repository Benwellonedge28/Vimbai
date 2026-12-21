<!-- Reconcile planned and accepted execution; planned design only, no implementation claimed. -->

# Ownership

This file owns compare exact planned, reported and accepted units.

# Does not own

This file does not own admission or starting unauthorized execution.

# Invariants

Ten planned, nine reported and seven accepted remain distinct across lost-response resume.

# Integration

~~~text
Approved release and scoped acceptance receipt
   ↓
Reconcile planned and accepted execution
   ↓
Execution projection
~~~

# Scalability

Page covered accepted slices.

# Determinism

Pin original operation and scope.

# Resource safety

Do not increase accepted quantity from reported units.

# Errors

ReleaseMissing and OriginalOutcomeUnknown.

# Serialization

Retain original quantity roles and durable receipt.

# Testing

**Proposed; NotRun.** Resume lost reply: exactly seven and never another seven.
