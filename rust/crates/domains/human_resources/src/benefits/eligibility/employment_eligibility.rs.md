<!-- Employment basis for enrolment; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify existing employment evidence for approved plan period.

# Does not own

This file does not own claiming insurance coverage or deducting pay.

# Invariants

January employment evidence cannot qualify unrelated or overlapping enrolment automatically.

# Integration

~~~text
Qualified employment interval and plan edition
   ↓
Employment basis for enrolment
   ↓
Enrolment qualification
~~~

# Scalability

Page worker/plan interval evidence.

# Determinism

Use exact applicable effective boundaries.

# Resource safety

Do not admit coverage from deduction.

# Errors

PeriodIncompatible, CoverageUnverified.

# Serialization

Record eligibility and external coverage refs independently.

# Testing

**Proposed; NotRun.** Eligible January still rejects duplicate enrolment.
