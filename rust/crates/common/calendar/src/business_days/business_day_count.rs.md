<!-- Qualified business-day count; planned design only, no implementation claimed. -->

# Ownership

This file owns counting eligible business days under an exact approved calendar and range.

# Does not own

This file does not own deciding market cutoffs or determining interest.

# Invariants

A shortened day and full day can be separate states. Count according to explicit policy and half-open bounds, not locale or UTC default.

# Integration

~~~text
Calendar edition and requested interval
   ↓
Qualified business-day count
   ↓
Business-day projection
~~~

# Scalability

Use indexed pages and validated endpoints.

# Determinism

Freeze holiday/working calendar and count policy.

# Resource safety

Cancellation returns incomplete rather than a false zero.

# Errors

CoverageIncomplete and InvalidInterval differ.

# Serialization

Record interval, qualified count and calendar edition.

# Testing

**Proposed; NotRun.** A declared holiday is excluded; abbreviated workday follows its approved count policy.
