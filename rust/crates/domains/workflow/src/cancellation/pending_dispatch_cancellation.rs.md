<!-- Cancel only unadmitted action; planned design only, no implementation claimed. -->

# Ownership

This file owns record cancellation candidate for pending work without hiding applied result.

# Does not own

This file does not own automatic undo or retry.

# Invariants

Resolve original pending owner result before claiming no effect; stop only valid unadmitted intent.

# Integration

~~~text
Pending action and original receipt lookup
   ↓
Cancel only unadmitted action
   ↓
Workflow cancellation
~~~

# Scalability

Page queued intent by scoped identities.

# Determinism

Keep decision and owner state cuts separate.

# Resource safety

No reversal triggered by pending status.

# Errors

DispatchOutcomeUnknown.

# Serialization

Store pending cancellation and original outcome refs.

# Testing

**Proposed; NotRun.** Lost reply with eventual committed owner remains applied.
