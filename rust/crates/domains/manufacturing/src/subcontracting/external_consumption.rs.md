<!-- Contractor consumption proof display; planned design only, no implementation claimed. -->

# Ownership

This file owns contractor consumption proof display under a qualified administrative scope.

# Does not own

This file does not own physical actuation, instruction generation, outward communication, payment or journal effects.

# Invariants

Only qualified units observed externally are shown as consumed.

# Integration

~~~text
Scoped manufacturing administrative or owner observation
   ↓
Contractor consumption proof display
   ↓
Authorized history, diagnostics or evidence qualification reader
~~~

# Scalability

Read scoped external consumption evidence in bounded pages at named cut.

# Determinism

Preserve original component identity, policy edition, exact amounts and cut when reproducing contractor consumption proof display.

# Resource safety

Keep unqualified effects out of accepted displays while retaining original evidence.

# Errors

IncompleteExternalConsumptionEvidence, ScopeMismatch.

# Serialization

Serialize typed owner proof, observed phase and identity separately from aggregate or display labels.

# Testing

**Proposed; NotRun.** Synthetic: Only qualified units observed externally are shown as consumed. Verify no real external activity.
