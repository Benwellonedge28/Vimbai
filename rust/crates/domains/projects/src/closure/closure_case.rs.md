<!-- Open conditional handover case; planned design only, no implementation claimed. -->

# Ownership

This file owns record closure blockers and scoped owner proof slots.

# Does not own

This file does not own confirming asset transfer or settlement.

# Invariants

Two accepted of three dispatched and one conditional defect keep case open.

# Integration

~~~text
Scoped handover scenario and outstanding defect
   ↓
Open conditional handover case
   ↓
Closure review
~~~

# Scalability

Page open conditions by responsible actor.

# Determinism

Pin decision and effective evidence cutoff.

# Resource safety

No hidden unblock from dispatch status.

# Errors

ConditionalClosure.

# Serialization

Keep accepted and conditional cases explicitly.

# Testing

**Proposed; NotRun.** Three dispatched with one conditional remains unconfirmed.
