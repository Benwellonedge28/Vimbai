<!-- Transfer line ancestry; planned design only, no implementation claimed. -->

# Ownership

This file owns transfer line ancestry under a qualified administrative scope.

# Does not own

This file does not own physical actuation, instruction generation, outward communication, payment or journal effects.

# Invariants

Source and destination lot IDs remain exact even when counts match.

# Integration

~~~text
Scoped inventory administrative or owner observation
   ↓
Transfer line ancestry
   ↓
Authorized history, diagnostics or evidence qualification reader
~~~

# Scalability

Read scoped transfer line evidence in bounded pages at named cut.

# Determinism

Preserve original component identity, policy edition, exact amounts and cut when reproducing transfer line ancestry.

# Resource safety

Keep unqualified effects out of accepted displays while retaining original evidence.

# Errors

IncompleteTransferLineEvidence, ScopeMismatch.

# Serialization

Serialize typed owner proof, observed phase and identity separately from aggregate or display labels.

# Testing

**Proposed; NotRun.** Synthetic: Source and destination lot IDs remain exact even when counts match. Verify no real external activity.
