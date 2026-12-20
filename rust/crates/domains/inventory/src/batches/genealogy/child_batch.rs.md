<!-- Descendant evidence projection; planned design only, no implementation claimed. -->

# Ownership

This file owns descendant evidence projection under a qualified administrative scope.

# Does not own

This file does not own physical actuation, instruction generation, outward communication, payment or journal effects.

# Invariants

One linked child remains held, while unrelated same SKU record independent.

# Integration

~~~text
Scoped inventory administrative or owner observation
   ↓
Descendant evidence projection
   ↓
Authorized history, diagnostics or evidence qualification reader
~~~

# Scalability

Read scoped child batch evidence in bounded pages at named cut.

# Determinism

Preserve original component identity, policy edition, exact amounts and cut when reproducing descendant evidence projection.

# Resource safety

Keep unqualified effects out of accepted displays while retaining original evidence.

# Errors

IncompleteChildBatchEvidence, ScopeMismatch.

# Serialization

Serialize typed owner proof, observed phase and identity separately from aggregate or display labels.

# Testing

**Proposed; NotRun.** Synthetic: One linked child remains held, while unrelated same SKU record independent. Verify no real external activity.
