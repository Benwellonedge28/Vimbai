<!-- Original owner proof for restructure; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify durable original outcome after lost reply.

# Does not own

This file does not own rerunning cutover.

# Invariants

Alternative proposal or lost replay cannot redo accepted cutover; owned original receipt readback needed.

# Integration

~~~text
Original operation, approved proposal and owner proof
   ↓
Original owner proof for restructure
   ↓
Restructuring recovery
~~~

# Scalability

Index by scoped semantic intent.

# Determinism

Check proposal digest and original operation.

# Resource safety

No new attempt on missing outcome.

# Errors

OutcomeUnknown, IntentConflict.

# Serialization

Keep original qualified receipt and changed draft apart.

# Testing

**Proposed; NotRun.** Lose reply after one activation; resolve original once.
