<!-- Unknown downstream result; planned design only, no implementation claimed. -->

# Ownership

This file owns retain unresolved downstream request and recovery identity.

# Does not own

This file does not own manual authority override or submitting a replacement.

# Invariants

Missing downstream receipt after request dispatch means OutcomeUnknown, neither rejected nor posted.

# Integration

~~~text
Stable original operation and scoped lookup
   ↓
Unknown downstream result
   ↓
Reconciliation recovery
~~~

# Scalability

Page pending scoped cursors and bound outstanding reads.

# Determinism

Pin request identity across restart.

# Resource safety

No fresh effect while original unresolved.

# Errors

OutcomeUnknown and ConfirmedAbsent are distinct.

# Serialization

Preserve original ID, attempt status and receipt presence.

# Testing

**Proposed; NotRun.** Simulate lost result and ensure no duplicate request or false posting status.
