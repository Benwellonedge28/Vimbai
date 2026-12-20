<!-- Current appointment on assignment approval; planned design only, no implementation claimed. -->

# Ownership

This file owns verify exact acting authority for approval action.

# Does not own

This file does not own creating manager grant.

# Invariants

Manager term ended; proposed successor without valid appointment cannot approve.

# Integration

~~~text
Current appointment proof and exact assignment intent
   ↓
Current appointment on assignment approval
   ↓
Assignment approval workflow
~~~

# Scalability

Resolve scoped acting terms in bounded lookups.

# Determinism

Pin original approval time and valid dates.

# Resource safety

No fallback to former manager.

# Errors

AppointmentExpired, AuthorityUnverified.

# Serialization

Retain approved intent, authority receipt and term refs.

# Testing

**Proposed; NotRun.** Former manager after expiry refuses; successor draft also refuses.
