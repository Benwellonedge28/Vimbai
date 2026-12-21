<!-- Uncertain outcome preserved; planned design only, no implementation claimed. -->

# Ownership

This file owns record explicitly unresolved approved correction operation until proof arrives.

# Does not own

This file does not own marking rejection or resubmitting mutation.

# Invariants

Commit reply lost remains OutcomeUnknown, not aborted; exact owner lookup eventually qualifies one outcome.

# Integration

~~~text
Original operation and verified current scope readback
   ↓
Uncertain outcome preserved
   ↓
HR recovery monitor
~~~

# Scalability

Page original unknown operation keys.

# Determinism

Pin scope and source digest.

# Resource safety

Keep missing evidence out of completion counts.

# Errors

OutcomeUnknown, ScopeDenied.

# Serialization

Encode original key and last verified stage.

# Testing

**Proposed; NotRun.** Withhold receipt, ensure no abort or duplicate command.
