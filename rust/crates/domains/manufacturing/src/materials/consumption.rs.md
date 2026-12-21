<!-- Consumed quantity observation; planned design only, no implementation claimed. -->

# Ownership

This file owns consumed quantity observation under a qualified administrative scope.

# Does not own

This file does not own physical actuation, instruction generation, outward communication, payment or journal effects.

# Invariants

Admit eight only against independently recorded ten issued.

# Integration

~~~text
Scoped manufacturing administrative or owner observation
   ↓
Consumed quantity observation
   ↓
Authorized history, diagnostics or evidence qualification reader
~~~

# Scalability

Read scoped consumption evidence in bounded pages at named cut.

# Determinism

Preserve original component identity, policy edition, exact amounts and cut when reproducing consumed quantity observation.

# Resource safety

Keep unqualified effects out of accepted displays while retaining original evidence.

# Errors

IncompleteConsumptionEvidence, ScopeMismatch.

# Serialization

Serialize typed owner proof, observed phase and identity separately from aggregate or display labels.

# Testing

**Proposed; NotRun.** Synthetic: Admit eight only against independently recorded ten issued. Verify no real external activity.
