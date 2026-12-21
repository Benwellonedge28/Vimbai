<!-- Original attempt reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns resolving the original notification attempt after a lost reply.

# Does not own

This file does not own dispatching messages or granting fallback permission.

# Invariants

Do not replace an unresolved original with a new logical send. Retain the original expiry and scope.

# Integration

~~~text
Durable attempt and provider evidence lookup
   ↓
Original attempt reconciliation
   ↓
Retry eligibility
~~~

# Scalability

Page outstanding attempts and deduplicate lookups by operation.

# Determinism

Pin observation and original attempt revision.

# Resource safety

Use status-only scope; do not retrieve message content.

# Errors

ReceiptConflict, ExpiredIntent and UnknownOutcome differ.

# Serialization

Record original operation, attempt, expiry and distinct evidence ref.

# Testing

**Proposed; NotRun.** Simulate attempt accepted then lost reply; lookup finds original and no second send occurs.
