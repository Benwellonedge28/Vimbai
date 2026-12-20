<!-- Scoped batch identity; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped batch identity under a qualified administrative scope.

# Does not own

This file does not own physical actuation, instruction generation, outward communication, payment or journal effects.

# Invariants

Catalogue alias cannot merge different lots across actual owners.

# Integration

~~~text
Scoped inventory administrative or owner observation
   ↓
Scoped batch identity
   ↓
Authorized history, diagnostics or evidence qualification reader
~~~

# Scalability

Read scoped batch identity evidence in bounded pages at named cut.

# Determinism

Preserve original component identity, policy edition, exact amounts and cut when reproducing scoped batch identity.

# Resource safety

Keep unqualified effects out of accepted displays while retaining original evidence.

# Errors

IncompleteBatchIdentityEvidence, ScopeMismatch.

# Serialization

Serialize typed owner proof, observed phase and identity separately from aggregate or display labels.

# Testing

**Proposed; NotRun.** Synthetic: Catalogue alias cannot merge different lots across actual owners. Verify no real external activity.
