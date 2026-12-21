<!-- Qualify recurrence; planned design only, no implementation claimed. -->

# Ownership

This file owns Define selection of due candidate and accepted anchor proof without scheduling live work.

# Does not own

This file does not own Runtime execution or service approval.

# Invariants

Usage and calendar triggers for same recurrence cannot duplicate due record

# Integration

~~~text
Calendar and accepted service references
   ↓
Qualify recurrence
   ↓
Scheduler integration
~~~

# Scalability

Index by object, task and anchor

# Determinism

Stable recurrence key across trigger order

# Resource safety

No reset on draft activity

# Errors

Unqualified anchor unresolved

# Serialization

Scoped recurrence key and trigger coverage

# Testing

**Proposed; NotRun.** Two due triggers and draft service yield one recurrence
