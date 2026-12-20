<!-- Cancellation versus already committed effect; planned design only, no implementation claimed. -->

# Ownership

This file owns classifying original step outcomes at cancellation.

# Does not own

This file does not own undoing effects or initiating writes.

# Invariants

Resolve original receipt; cancellation cannot erase an effect the owner already committed.

# Integration

~~~text
Cancellation and original operation refs
   ↓
Cancellation versus already committed effect
   ↓
Cancellation report
~~~

# Scalability

Page scoped steps and outcomes.

# Determinism

Freeze cancellation revision and original refs.

# Resource safety

Do not repeat unknown changes.

# Errors

AlreadyApplied, Unknown and NotApplied differ.

# Serialization

Store cancellation record and original effect independently.

# Testing

**Proposed; NotRun.** Owner commits before lost reply; after cancel the original remains applied, with no reversal triggered.
