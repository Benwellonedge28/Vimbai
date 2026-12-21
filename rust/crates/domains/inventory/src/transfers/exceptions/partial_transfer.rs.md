<!-- Partial movement evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns partial movement evidence under a qualified administrative scope.

# Does not own

This file does not own physical actuation, instruction generation, outward communication, payment or journal effects.

# Invariants

Do not fill unconfirmed destination quantities from a transport status.

# Integration

~~~text
Scoped inventory administrative or owner observation
   ↓
Partial movement evidence
   ↓
Authorized history, diagnostics or evidence qualification reader
~~~

# Scalability

Read scoped partial transfer evidence in bounded pages at named cut.

# Determinism

Preserve original component identity, policy edition, exact amounts and cut when reproducing partial movement evidence.

# Resource safety

Keep unqualified effects out of accepted displays while retaining original evidence.

# Errors

IncompletePartialTransferEvidence, ScopeMismatch.

# Serialization

Serialize typed owner proof, observed phase and identity separately from aggregate or display labels.

# Testing

**Proposed; NotRun.** Synthetic: Do not fill unconfirmed destination quantities from a transport status. Verify no real external activity.
