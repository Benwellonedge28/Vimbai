<!-- Appropriation identity for commitments; planned design only, no implementation claimed. -->

# Ownership

This file owns stable scoped appropriation reference.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Identity includes Book and authorized edition; reserve against that envelope only.

# Integration

~~~text
Approved appropriation owner
   ↓
Appropriation identity for commitments
   ↓
Budgeting admission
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

appropriation_id and authority_rev

# Testing

**Proposed; NotRun.** USD40 reserve rejected after USD70 of approved100 committed; another edition cannot rescue demand.
