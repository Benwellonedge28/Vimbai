<!-- Missing movement exception; planned design only, no implementation claimed. -->

# Ownership

This file owns missing movement exception under a qualified administrative scope.

# Does not own

This file does not own physical actuation, instruction generation, outward communication, payment or journal effects.

# Invariants

Missing receipt opens review not replacement inventory.

# Integration

~~~text
Scoped inventory administrative or owner observation
   ↓
Missing movement exception
   ↓
Authorized history, diagnostics or evidence qualification reader
~~~

# Scalability

Read scoped missing transfer evidence in bounded pages at named cut.

# Determinism

Preserve original component identity, policy edition, exact amounts and cut when reproducing missing movement exception.

# Resource safety

Keep unqualified effects out of accepted displays while retaining original evidence.

# Errors

IncompleteMissingTransferEvidence, ScopeMismatch.

# Serialization

Serialize typed owner proof, observed phase and identity separately from aggregate or display labels.

# Testing

**Proposed; NotRun.** Synthetic: Missing receipt opens review not replacement inventory. Verify no real external activity.
