<!-- Rejected destination observation; planned design only, no implementation claimed. -->

# Ownership

This file owns rejected destination observation under a qualified administrative scope.

# Does not own

This file does not own physical actuation, instruction generation, outward communication, payment or journal effects.

# Invariants

Rejected destination evidence never counts as accepted inventory.

# Integration

~~~text
Scoped inventory administrative or owner observation
   ↓
Rejected destination observation
   ↓
Authorized history, diagnostics or evidence qualification reader
~~~

# Scalability

Read scoped rejected transfer evidence in bounded pages at named cut.

# Determinism

Preserve original component identity, policy edition, exact amounts and cut when reproducing rejected destination observation.

# Resource safety

Keep unqualified effects out of accepted displays while retaining original evidence.

# Errors

IncompleteRejectedTransferEvidence, ScopeMismatch.

# Serialization

Serialize typed owner proof, observed phase and identity separately from aggregate or display labels.

# Testing

**Proposed; NotRun.** Synthetic: Rejected destination evidence never counts as accepted inventory. Verify no real external activity.
