<!-- Live role evidence on protected action; planned design only, no implementation claimed. -->

# Ownership

This file owns verify original manager proof and current authorization.

# Does not own

This file does not own creating further role grants.

# Invariants

Appointment expires noon; 12:01 action cannot reuse old scoped evidence or another Book current grant.

# Integration

~~~text
Appointment interval and actor live rights
   ↓
Live role evidence on protected action
   ↓
Decision guard
~~~

# Scalability

Resolve exact role scope before reading restricted data.

# Determinism

Pin expiry comparison and action time basis.

# Resource safety

No alternate Book details in denial.

# Errors

AuthorityExpired, ScopeMismatch.

# Serialization

Keep safe decision and private proof ref.

# Testing

**Proposed; NotRun.** 12:01 stale proof denies state change.
