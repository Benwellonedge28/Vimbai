<!-- Fiscal-period mandate pin; planned design only, no implementation claimed. -->

# Ownership

This file owns fiscal-year coordinate for authority evaluation.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Do not resolve historical decision against present-year mandate simply because institution and officer agree.

# Integration

~~~text
Fiscal calendar and mandate owners
   ↓
Fiscal-period mandate pin
   ↓
Authorization reader
~~~

# Scalability

Bound work by scoped records and stable continuation; no implicit total cap.

# Determinism

Pin Book, effective cut, configuration and owner evidence before evaluating.

# Resource safety

Use exact arithmetic, honor cancellation and preserve previous durable state.

# Errors

WrongScope, UnverifiedEvidence, Incomplete when corresponding qualification fails.

# Serialization

fiscal_year_id and calendar version

# Testing

**Proposed; NotRun.** F1 approval preserves F1 mandate after rollover; new F2 decision cannot use it after expiry.
