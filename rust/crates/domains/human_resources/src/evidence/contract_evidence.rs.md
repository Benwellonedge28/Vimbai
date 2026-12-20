<!-- Operative term evidence independent from offer; planned design only, no implementation claimed. -->

# Ownership

This file owns reference current valid contract acceptance proof.

# Does not own

This file does not own advancing employment without acceptance.

# Invariants

Unaccepted fixed-term extension cannot qualify later time or replace original end.

# Integration

~~~text
Original accepted contract, proposed extension and optional qualifying receipt
   ↓
Operative term evidence independent from offer
   ↓
Time eligibility review
~~~

# Scalability

Lookup exact term revision by worker and cutoff.

# Determinism

Pin acceptance/version and effective intervals.

# Resource safety

Do not assume accepted from offer existence.

# Errors

ContractAcceptanceMissing.

# Serialization

Retain original operative terms and proposal separate.

# Testing

**Proposed; NotRun.** Absent successor acceptance means later worked time unqualified.
