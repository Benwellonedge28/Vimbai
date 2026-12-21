<!-- Transfer hold reference; planned design only, no implementation claimed. -->

# Ownership

This file owns transfer hold reference under a qualified administrative scope.

# Does not own

This file does not own physical actuation, instruction generation, outward communication, payment or journal effects.

# Invariants

Two requests of six cannot both reserve ten owned units.

# Integration

~~~text
Scoped inventory administrative or owner observation
   ↓
Transfer hold reference
   ↓
Authorized history, diagnostics or evidence qualification reader
~~~

# Scalability

Read scoped transfer reservation evidence in bounded pages at named cut.

# Determinism

Preserve original component identity, policy edition, exact amounts and cut when reproducing transfer hold reference.

# Resource safety

Keep unqualified effects out of accepted displays while retaining original evidence.

# Errors

IncompleteTransferReservationEvidence, ScopeMismatch.

# Serialization

Serialize typed owner proof, observed phase and identity separately from aggregate or display labels.

# Testing

**Proposed; NotRun.** Synthetic: Two requests of six cannot both reserve ten owned units. Verify no real external activity.
