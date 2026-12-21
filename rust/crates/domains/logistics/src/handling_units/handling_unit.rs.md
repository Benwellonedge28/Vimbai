<!-- Scoped handling-unit identity; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped handling-unit identity under a qualified administrative scope.

# Does not own

This file does not own physical actuation, instruction generation, outward communication, payment or journal effects.

# Invariants

Same label cannot merge independently tracked acceptance histories.

# Integration

~~~text
Scoped logistics administrative or owner observation
   ↓
Scoped handling-unit identity
   ↓
Authorized history, diagnostics or evidence qualification reader
~~~

# Scalability

Read scoped handling unit evidence in bounded pages at named cut.

# Determinism

Preserve original component identity, policy edition, exact amounts and cut when reproducing scoped handling-unit identity.

# Resource safety

Keep unqualified effects out of accepted displays while retaining original evidence.

# Errors

IncompleteHandlingUnitEvidence, ScopeMismatch.

# Serialization

Serialize typed owner proof, observed phase and identity separately from aggregate or display labels.

# Testing

**Proposed; NotRun.** Synthetic: Same label cannot merge independently tracked acceptance histories. Verify no real external activity.
