# business_days/business_day_count.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Finding, adding and counting are in `business_days/working_days.rs`.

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
