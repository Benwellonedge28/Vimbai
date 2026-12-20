<!-- Worker correction proposal; planned design only, no implementation claimed. -->

# Ownership

This file owns accept qualified submission as draft request.

# Does not own

This file does not own approving corrected hours or payroll.

# Invariants

Late +1 approved separately can route to adjustment; worker-submitted +1 alone does not revise seven approved.

# Integration

~~~text
Worker request and original period/time evidence
   ↓
Worker correction proposal
   ↓
Time correction workflow
~~~

# Scalability

Page draft requests under worker scope.

# Determinism

Pin original baseline approval and new intent digest.

# Resource safety

No payroll writes on draft.

# Errors

CorrectionPending, RequestConflict.

# Serialization

Store original observation link and exact signed duration.

# Testing

**Proposed; NotRun.** Submit late correction and verify approved seven unchanged until owner decision.
