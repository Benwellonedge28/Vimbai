<!-- Temporary assignment edition proof; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve exact old profile and original interval.

# Does not own

This file does not own creating entitlement from new profile.

# Invariants

Sector requirements update cannot reinterpret former temporary assignment; unresolved new credential prompts review.

# Integration

~~~text
Temporary assignment proof and versioned role profile
   ↓
Temporary assignment edition proof
   ↓
Assignment history/admission
~~~

# Scalability

Page scoped effective intervals.

# Determinism

Pin governing profile version per assignment.

# Resource safety

Never apply expired credential to new scope.

# Errors

TemporaryAssignmentUnverified.

# Serialization

Keep historical profile and newly requested proof separately.

# Testing

**Proposed; NotRun.** Change profile and old assignment verification stays same.
