<!-- Approved template not active instance; planned design only, no implementation claimed. -->

# Ownership

This file owns qualifying a scoped administrative instance for activation.

# Does not own

This file does not own running attachments or external actions.

# Invariants

Default template can prepare an inert draft; activation is independently scoped to exact version.

# Integration

~~~text
Approved catalogue and activation intent
   ↓
Approved template not active instance
   ↓
Lifecycle planner
~~~

# Scalability

Resolve exact registry edition.

# Determinism

Pin template and instance versions.

# Resource safety

Reject unsupported executable attachments without evaluation.

# Errors

UnregisteredCapability and AuthorityMissing stay inactive.

# Serialization

Store template revision, instance and separate approval ref.

# Testing

**Proposed; NotRun.** Approved review template without instance authority stays disabled.
