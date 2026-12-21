<!-- Transfer identity and ancestry; planned design only, no implementation claimed. -->

# Ownership

This file owns transfer identity and ancestry under a qualified administrative scope.

# Does not own

This file does not own physical actuation, instruction generation, outward communication, payment or journal effects.

# Invariants

Replay same scoped command produces one movement; changed bytes conflict.

# Integration

~~~text
Scoped inventory administrative or owner observation
   ↓
Transfer identity and ancestry
   ↓
Authorized history, diagnostics or evidence qualification reader
~~~

# Scalability

Read scoped transfer evidence in bounded pages at named cut.

# Determinism

Preserve original component identity, policy edition, exact amounts and cut when reproducing transfer identity and ancestry.

# Resource safety

Keep unqualified effects out of accepted displays while retaining original evidence.

# Errors

IncompleteTransferEvidence, ScopeMismatch.

# Serialization

Serialize typed owner proof, observed phase and identity separately from aggregate or display labels.

# Testing

**Proposed; NotRun.** Synthetic: Replay same scoped command produces one movement; changed bytes conflict. Verify no real external activity.
