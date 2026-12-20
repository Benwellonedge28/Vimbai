<!-- Activation edition fence; planned design only, no implementation claimed. -->

# Ownership

This file owns eligibility and active pointer candidate for exact edition.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Do not activate edited content with stale evidence; active or published accounting state remains independently governed.

# Integration

~~~text
Approved edition and authority read
   ↓
Activation edition fence
   ↓
Budget lifecycle gate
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

edition_id, authority_ref, expected_head

# Testing

**Proposed; NotRun.** Approval R1 cannot activate changed R2; old Accounting statement unchanged.
