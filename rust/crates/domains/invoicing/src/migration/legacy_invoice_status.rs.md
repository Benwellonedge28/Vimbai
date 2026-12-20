<!-- Interpret legacy state separately; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserved legacy shape with qualification.

# Does not own

This file does not own Payment execution, cash movement, automatic external dispatch or authoritative journal effects.

# Invariants

Paid label no discharge or posting proof.

# Integration

~~~text
Legacy status label and independent evidence
   ↓
Interpret legacy state separately
   ↓
Authorized administrative and historical evidence consumers
~~~

# Scalability

Page scoped facts under one fixed cut and preserve omissions.

# Determinism

Pin original scope, exact native Money, effective rules and source versions.

# Resource safety

Protect retained identities and originals from stale or unqualified evidence.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry owner-qualified references and independent observation, approval and durable effect statuses.

# Testing

**Proposed; NotRun.** USD 100 issued and USD 30 observed: restore original decision after reply loss. Without independently qualified application still USD 100 due; after application USD 70, journal not posted until owner receipt.
