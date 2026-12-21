<!-- Refer to existing verified coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns validate provider-owned insurance coverage evidence.

# Does not own

This file does not own enrolling or moving funds.

# Invariants

Employer benefit enrolment and deduction are not provider coverage proof.

# Integration

~~~text
Qualified provider reference plus scoped benefits subject
   ↓
Refer to existing verified coverage
   ↓
Benefits read view
~~~

# Scalability

Resolve allowed coverage refs in batches.

# Determinism

Pin provider edition and effective interval.

# Resource safety

Never copy unrelated private dependants.

# Errors

CoverageUnverified, SubjectMismatch.

# Serialization

Persist opaque coverage ref and scope-limited status.

# Testing

**Proposed; NotRun.** Remove provider receipt and retain enrolment separately.
