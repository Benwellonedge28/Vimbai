<!-- Institution-scoped delegation; planned design only, no implementation claimed. -->

# Ownership

This file owns mapping of approved actions to institution and fiscal year.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

An identical role label does not grant access to another institution.

# Integration

~~~text
Mandate and identity evidence owners
   ↓
Institution-scoped delegation
   ↓
Public Finance queries and commands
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

mandate_id and approved scope separately

# Testing

**Proposed; NotRun.** Institution A F1 qualifies under mandate; institution B same role denied.
