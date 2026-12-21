<!-- Independent coverage-change requirement; planned design only, no implementation claimed. -->

# Ownership

This file owns record pending evidence needed for coverage update.

# Does not own

This file does not own changing policy or receiving premiums.

# Invariants

A deduction cannot satisfy independent insurance coverage outcome.

# Integration

~~~text
Benefits enrolment decision and insurance-owner evidence requirements
   ↓
Independent coverage-change requirement
   ↓
Benefits coordination
~~~

# Scalability

Index purpose-scoped unresolved receipts.

# Determinism

Match employer, plan and coverage period.

# Resource safety

No coverage assertion or financial instruction from deduction.

# Errors

CoverageUnverified, ScopeMismatch.

# Serialization

Store requested change and separate independent outcome.

# Testing

**Proposed; NotRun.** January deduction alone does not confirm coverage.
