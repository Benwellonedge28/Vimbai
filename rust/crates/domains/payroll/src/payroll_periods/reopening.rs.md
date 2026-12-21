<!-- Explicit separate reopening review; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify separately approved eligibility to reopen.

# Does not own

This file does not own automatically reopening or updating wages.

# Invariants

Late approved hours do not automatically reopen old USD240 payroll.

# Integration

~~~text
Closed period and separately qualified review scope
   ↓
Explicit separate reopening review
   ↓
Payroll period owner
~~~

# Scalability

Read original closed references once.

# Determinism

Pin actual approval and expected period version.

# Resource safety

No implicit reopen from external evidence.

# Errors

ReopeningNotAuthorized.

# Serialization

Record original close and independent action if eligible.

# Testing

**Proposed; NotRun.** Add late +2h without reopen authority; no changes.
