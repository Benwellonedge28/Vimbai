<!-- Route recognition separately; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified original accounting intent.

# Does not own

This file does not own Committing journal.

# Invariants

Use correlated accrual source and linked invoice; request does not prove changed balance.

# Integration

~~~text
Accepted facts
   ↓
Route recognition separately
   ↓
Accounting service
~~~

# Scalability

Bound staged requests.

# Determinism

Pin original digest.

# Resource safety

No implicit replacement.

# Errors

CorrelationMissing.

# Serialization

Source identities and intent.

# Testing

**Proposed; NotRun.** Two matching USD100 sources cannot yield dual recognized obligation.
