<!-- Released allotment context; planned design only, no implementation claimed. -->

# Ownership

This file owns typed authority, released cap and qualified active edition.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Commitment admission compares with released cap, not enacted ceiling. Both values remain separately readable.

# Integration

~~~text
Fiscal authority and Budgeting release evidence
   ↓
Released allotment context
   ↓
Commitment review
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

enacted_money, released_money and edition

# Testing

**Proposed; NotRun.** USD100 enacted / USD60 released cannot authorize USD70 commitment.
