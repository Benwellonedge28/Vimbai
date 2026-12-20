<!-- Integrated planning edition lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve scoped proposal and its compared inputs.

# Does not own

This file does not own authorizing work release.

# Invariants

Mismatch between cost and scope revisions produces incompatible candidate and prior plan remains approved.

# Integration

~~~text
Prior plan and updated assumptions
   ↓
Integrated planning edition lineage
   ↓
Review workflow
~~~

# Scalability

Page immutable plan component editions.

# Determinism

Bind proposed plan digest to both inputs.

# Resource safety

No activation on incompatible plan.

# Errors

InputEditionMismatch.

# Serialization

Store prior and proposed version refs separately.

# Testing

**Proposed; NotRun.** Submit mixed revision plan and keep original active.
