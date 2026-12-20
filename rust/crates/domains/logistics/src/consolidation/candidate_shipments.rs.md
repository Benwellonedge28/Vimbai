<!-- Candidate consignment grouping; planned design only, no implementation claimed. -->

# Ownership

This file owns candidate consignment grouping under a qualified administrative scope.

# Does not own

This file does not own physical actuation, instruction generation, outward communication, payment or journal effects.

# Invariants

Two evidence sources cannot duplicate seven accepted units during grouping.

# Integration

~~~text
Scoped logistics administrative or owner observation
   ↓
Candidate consignment grouping
   ↓
Authorized history, diagnostics or evidence qualification reader
~~~

# Scalability

Read scoped candidate shipments evidence in bounded pages at named cut.

# Determinism

Preserve original component identity, policy edition, exact amounts and cut when reproducing candidate consignment grouping.

# Resource safety

Keep unqualified effects out of accepted displays while retaining original evidence.

# Errors

IncompleteCandidateShipmentsEvidence, ScopeMismatch.

# Serialization

Serialize typed owner proof, observed phase and identity separately from aggregate or display labels.

# Testing

**Proposed; NotRun.** Synthetic: Two evidence sources cannot duplicate seven accepted units during grouping. Verify no real external activity.
