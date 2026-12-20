<!-- Approved external contract selection; planned design only, no implementation claimed. -->

# Ownership

This file owns matching an approved connector to the requested operation edition.

# Does not own

This file does not own issuing requests or owning public API policy.

# Invariants

Registration alone does not qualify every contract edition. Unsupported versions fail before dispatch.

# Integration

~~~text
Approved registry and connector request
   ↓
Approved external contract selection
   ↓
Operation planner
~~~

# Scalability

Index by scoped connector and capability.

# Determinism

Resolve explicit version or approved mapping.

# Resource safety

Do not open a provider session before qualification.

# Errors

UnsupportedEdition and MissingApproval block use.

# Serialization

Store scoped connector, requested edition and approval reference.

# Testing

**Proposed; NotRun.** Only edition one approved; edition two produces no provider call.
