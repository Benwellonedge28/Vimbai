<!-- Batch quantity status; planned design only, no implementation claimed. -->

# Ownership

This file owns batch quantity status under a qualified administrative scope.

# Does not own

This file does not own physical actuation, instruction generation, outward communication, payment or journal effects.

# Invariants

Held quantity stays separate from stock that may remain available.

# Integration

~~~text
Scoped inventory administrative or owner observation
   ↓
Batch quantity status
   ↓
Authorized history, diagnostics or evidence qualification reader
~~~

# Scalability

Read scoped batch quantity evidence in bounded pages at named cut.

# Determinism

Preserve original component identity, policy edition, exact amounts and cut when reproducing batch quantity status.

# Resource safety

Keep unqualified effects out of accepted displays while retaining original evidence.

# Errors

IncompleteBatchQuantityEvidence, ScopeMismatch.

# Serialization

Serialize typed owner proof, observed phase and identity separately from aggregate or display labels.

# Testing

**Proposed; NotRun.** Synthetic: Held quantity stays separate from stock that may remain available. Verify no real external activity.
