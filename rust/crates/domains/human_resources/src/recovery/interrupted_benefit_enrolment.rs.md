<!-- Resolve enrolment before trying again; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify original accepted window from same identity.

# Does not own

This file does not own deducting pay or asserting insurer coverage.

# Invariants

January request replay cannot create overlapping enlistment; later distinct window independently eligible.

# Integration

~~~text
Scoped enrolment attempt and original proof
   ↓
Resolve enrolment before trying again
   ↓
Benefits recovery
~~~

# Scalability

Search worker/plan window index.

# Determinism

Use exact dates and approved revision.

# Resource safety

No automatic deduction or provider confirmation.

# Errors

OverlapConflict, OutcomeUnknown.

# Serialization

Store original accepted dates and receipt.

# Testing

**Proposed; NotRun.** Replayed January still one enrolment, no claim of coverage.
