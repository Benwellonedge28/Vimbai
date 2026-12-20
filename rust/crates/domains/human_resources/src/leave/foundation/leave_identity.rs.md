<!-- Leave request replay identity; planned design only, no implementation claimed. -->

# Ownership

This file owns bind exact subject scope, interval and source quantity.

# Does not own

This file does not own approving or debiting entitlement.

# Invariants

Same admitted 0.75 request replay returns prior result; missing quantity not equivalent.

# Integration

~~~text
Original scoped leave request intent
   ↓
Leave request replay identity
   ↓
Leave admission owner
~~~

# Scalability

Index by worker/plan plus original ID.

# Determinism

Stable digest over unit and interval.

# Resource safety

Reject changed payload before mutation.

# Errors

IntentConflict, QuantityUnknown.

# Serialization

Store stable original class, ID and basis.

# Testing

**Proposed; NotRun.** Replay does not consume twice; altered basis cannot match.
