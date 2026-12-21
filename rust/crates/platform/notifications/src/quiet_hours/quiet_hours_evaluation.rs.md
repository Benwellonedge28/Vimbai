<!-- Quiet-hours resolve explicit clock transition policy; planned design only, no implementation claimed. -->

# Ownership

This file owns defer/review eligibility under scoped channel preference.

# Does not own

This file does not own dispatch or replacing an unavailable channel.

# Invariants

Legacy stores quiet hours without enforcement. Qualified determination uses explicit zone rule for gaps/overlaps; resumption checks current recipient and same requested channel rather than silently substituting another.

# Integration

~~~text
Scoped channel, zone policy and preference
   ↓
Quiet-hours resolve explicit clock transition policy
   ↓
Deferred delivery scheduler
~~~

# Scalability

Bound window evaluation and persist next eligible review.

# Determinism

Freeze policy and timezone version initial then re-evaluate current scope.

# Resource safety

Do not record protected content or endpoint in timing logs.

# Errors

UnknownTimePolicy, ChannelUnavailable, DeferredUntil.

# Serialization

Evaluation instant, timezone/policy editions and next review.

# Testing

**Proposed; NotRun.** Clock transition inside quiet hours stays deferred; disabled email is not substituted.
