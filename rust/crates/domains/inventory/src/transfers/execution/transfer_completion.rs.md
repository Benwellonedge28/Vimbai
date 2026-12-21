<!-- Completed transfer lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns completed transfer lookup under a qualified administrative scope.

# Does not own

This file does not own physical actuation, instruction generation, outward communication, payment or journal effects.

# Invariants

Unknown reply preserves exact original movement ID and result.

# Integration

~~~text
Scoped inventory administrative or owner observation
   ↓
Completed transfer lookup
   ↓
Authorized history, diagnostics or evidence qualification reader
~~~

# Scalability

Read scoped transfer completion evidence in bounded pages at named cut.

# Determinism

Preserve original component identity, policy edition, exact amounts and cut when reproducing completed transfer lookup.

# Resource safety

Keep unqualified effects out of accepted displays while retaining original evidence.

# Errors

IncompleteTransferCompletionEvidence, ScopeMismatch.

# Serialization

Serialize typed owner proof, observed phase and identity separately from aggregate or display labels.

# Testing

**Proposed; NotRun.** Synthetic: Unknown reply preserves exact original movement ID and result. Verify no real external activity.
