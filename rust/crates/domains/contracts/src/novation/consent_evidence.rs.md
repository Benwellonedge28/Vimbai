<!-- Novation links all required party roles; planned design only, no implementation claimed. -->

# Ownership

This file owns role-bound consent evidence for proposed novation.

# Does not own

This file does not own deciding applicable law or releasing parties by inference.

# Invariants

Match governing required incoming, outgoing and continuing assent to exact original obligation and proposed successor. Delegation is not consent to replace the original obligor. Keep original active until all qualified evidence admits successor.

# Integration

~~~text
Governing rule and consent
   ↓
Novation links all required party roles
   ↓
Contract registry
~~~

# Scalability

Validate complete role set on one immutable edition.

# Determinism

Use scoped party IDs and consent revision, never labels.

# Resource safety

Only authorized references; no unnecessary agreement content.

# Errors

ContinuingConsentMissing, ConsentEditionMismatch, PartyRoleUnknown.

# Serialization

Original/proposed identities, consent refs by role and disposition.

# Testing

**Proposed; NotRun.** Delegation may remain valid while continuing consent is absent; no successor and no release.
