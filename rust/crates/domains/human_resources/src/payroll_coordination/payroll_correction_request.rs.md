<!-- HR correction handoff binds original accepted outcome; planned design only, no implementation claimed. -->

# Ownership

This file owns handoff and correlation to prior payroll inputs/results.

# Does not own

This file does not own calculating wage deltas, confirming settlement or posting.

# Invariants

Preserve accepted input and result linkage across scoped HR correction. Send only authorized time delta, not inferred pay. Record original request and accept/calculation outcomes separately; unknown response does not imply duplicate submission under a changed key.

# Integration

~~~text
Approved HR correction and prior Payroll references
   ↓
HR correction handoff binds original accepted outcome
   ↓
Payroll intake and HR reconciliation
~~~

# Scalability

Page worker/period deltas with unresolved coverage.

# Determinism

Freeze prior outcome and correcting revision with original ID.

# Resource safety

Send minimum needed HR input references only.

# Errors

PriorPayrollLinkMismatch, ReplayConflict, CorrectionOutcomeUnknown.

# Serialization

Opaque worker and prior input/result IDs, old/new time and response ref.

# Testing

**Proposed; NotRun.** 24→26 approved hours sends one +2 request. Payroll alone calculates adjustment; replay adds no request.
