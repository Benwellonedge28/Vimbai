<!-- Protected case identity; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve scoped case references without leaking pending allegations.

# Does not own

This file does not own deciding findings or changing pay.

# Invariants

Independent review pending leaves worker status/pay unchanged; unauthorized managers do not discover case.

# Integration

~~~text
Original scoped confidential case and live view grant
   ↓
Protected case identity
   ↓
Private HR review
~~~

# Scalability

Filter before paging/counting.

# Determinism

Use stable opaque case ID per scope.

# Resource safety

Do not confirm existence from errors.

# Errors

NotAuthorized, CaseStateUnknown internally.

# Serialization

Store opaque id and policy edition only on safe projections.

# Testing

**Proposed; NotRun.** Unauthorized lookup yields no title/count or effects.
