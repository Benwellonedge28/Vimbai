<!-- Acting capacity authority; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify acting manager evidence only if appointment actually active.

# Does not own

This file does not own creating rights from successor proposal.

# Invariants

Former term expires and successor proposal with no appointment cannot approve.

# Integration

~~~text
Owned assignment and valid term dates
   ↓
Acting capacity authority
   ↓
Manager authority resolver
~~~

# Scalability

Resolve narrow scope and active interval.

# Determinism

Match approval action time and appointment epoch.

# Resource safety

No inheritance through title or same Book.

# Errors

ActingAppointmentUnverified.

# Serialization

Keep original and proposed actor references separately.

# Testing

**Proposed; NotRun.** Successor draft cannot approve after old term end.
