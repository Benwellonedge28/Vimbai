<!-- Pending delivery outcome; planned design only, no implementation claimed. -->

# Ownership

This file owns represent unresolved attempt after prior durable intent.

# Does not own

This file does not own sending or cancelling messages itself.

# Invariants

Cancellation before result does not prove no attempt; current fence and original readback decide conditions.

# Integration

~~~text
Cancellation, original intent and optional result
   ↓
Pending delivery outcome
   ↓
Delivery recovery display
~~~

# Scalability

Read scoped pending states by upper bound.

# Determinism

Keep original attempt ID and current writer grant.

# Resource safety

No fresh send on ambiguity.

# Errors

DeliveryUnknown, FenceConflict.

# Serialization

Record stop intent separate from known attempt outcome.

# Testing

**Proposed; NotRun.** Cancel before reply; display unresolved without duplicate delivery.
