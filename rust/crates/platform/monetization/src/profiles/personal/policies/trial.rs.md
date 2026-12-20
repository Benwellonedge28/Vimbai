<!-- Personal trial eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns applying the trial policy of the specified Personal plan edition.

# Does not own

This file does not own creating charges or restricting authorized local data.

# Invariants

Personal USD3 disallows trial; an eligible explicitly accepted trial ends at its specified expiry and creates no charge by itself.

# Integration

~~~text
Plan edition and consent record
   ↓
Personal trial eligibility
   ↓
Trial eligibility and entitlement engine
~~~

# Scalability

Evaluate per Book and offer.

# Determinism

Use explicit UTC start and duration plus pinned policy.

# Resource safety

Avoid reading payment data to decide trial availability.

# Errors

TrialIneligible, ConsentMissing and TrialExpired differ.

# Serialization

Record exact plan edition, acceptance and start/expiration.

# Testing

**Proposed; NotRun.** Reject USD3 trial, expire eligible USD5 after 168 hours without automatic charge or loss of local data.
