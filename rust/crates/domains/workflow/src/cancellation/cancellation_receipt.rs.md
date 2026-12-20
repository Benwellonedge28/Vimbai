<!-- Cancellation receipt audit; planned design only, no implementation claimed. -->

# Ownership

This file owns bind admitted cancellation status and actual applied subset.

# Does not own

This file does not own compensating already-committed work.

# Invariants

Receipt names what is stopped vs committed; no automatic reversal from cancel.

# Integration

~~~text
Cancellation decision and original action readback
   ↓
Cancellation receipt audit
   ↓
Workflow trace
~~~

# Scalability

Index by original action and cancellation identity.

# Determinism

Require exact parent revision at receipt.

# Resource safety

No claiming canceled before owner proof.

# Errors

CancellationOutcomeUnknown.

# Serialization

Retain cancel result plus references to owner effects.

# Testing

**Proposed; NotRun.** One committed effect plus cancellation retains effect, no new finance action.
