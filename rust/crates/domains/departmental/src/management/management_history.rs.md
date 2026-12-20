<!-- Profile-independent management history; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve existing manager appointments across admin profile changes.

# Does not own

This file does not own amending HR or financial authorization.

# Invariants

Switch small-organization to enterprise profile leaves original role history, permissions and stable IDs unchanged.

# Integration

~~~text
Old/new approved profile refs and appointment history
   ↓
Profile-independent management history
   ↓
Management as-of view
~~~

# Scalability

Page exact stable assignments by scope.

# Determinism

Use frozen source dates, not current profile labels.

# Resource safety

Don't grant new authority from reporting transition.

# Errors

HistoryUnverified.

# Serialization

Retain original assignment identity and profile edition separately.

# Testing

**Proposed; NotRun.** Original records and ACL outcomes stay constant after profile transition.
