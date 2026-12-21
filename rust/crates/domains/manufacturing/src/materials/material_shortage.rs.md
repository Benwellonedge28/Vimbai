<!-- Material discrepancy report; planned design only, no implementation claimed. -->

# Ownership

This file owns material discrepancy report under a qualified administrative scope.

# Does not own

This file does not own physical actuation, instruction generation, outward communication, payment or journal effects.

# Invariants

Two issued but unused are separate from any missing required units.

# Integration

~~~text
Scoped manufacturing administrative or owner observation
   ↓
Material discrepancy report
   ↓
Authorized history, diagnostics or evidence qualification reader
~~~

# Scalability

Read scoped material shortage evidence in bounded pages at named cut.

# Determinism

Preserve original component identity, policy edition, exact amounts and cut when reproducing material discrepancy report.

# Resource safety

Keep unqualified effects out of accepted displays while retaining original evidence.

# Errors

IncompleteMaterialShortageEvidence, ScopeMismatch.

# Serialization

Serialize typed owner proof, observed phase and identity separately from aggregate or display labels.

# Testing

**Proposed; NotRun.** Synthetic: Two issued but unused are separate from any missing required units. Verify no real external activity.
