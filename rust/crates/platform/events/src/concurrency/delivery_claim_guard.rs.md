<!-- Fenced delivery resume; planned design only, no implementation claimed. -->

# Ownership

This file owns validating the current claim for one durable delivery intent.

# Does not own

This file does not own assuming cancellation reverses dispatch.

# Invariants

Once durable intent exists reconcile original attempt before a repeat; stale claims cannot advance status.

# Integration

~~~text
Durable intent and scoped claim store
   ↓
Fenced delivery resume
   ↓
Dispatch reconciler
~~~

# Scalability

Partition workers and page outstanding claims.

# Determinism

Apply compare-and-set with the recorded claim epoch.

# Resource safety

Prevent stale workers from recording outcomes.

# Errors

StaleClaim, OutcomeUnknown and BeforeDispatchCancellation differ.

# Serialization

Store original delivery and attempt, claim epoch and observed status.

# Testing

**Proposed; NotRun.** Cancel after intent, replace worker claim and observe that state stays unknown until original evidence arrives.
