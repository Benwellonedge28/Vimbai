<!-- Separate training and credential provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns retain authority-issued credential identity and interval.

# Does not own

This file does not own issuing or renewing credential.

# Invariants

Internal course completion is distinct from independently verified unexpired credential required for assignment.

# Integration

~~~text
Scoped certification ref and course evidence
   ↓
Separate training and credential provenance
   ↓
Qualification resolver
~~~

# Scalability

Index verified issuer refs by worker and applicable role.

# Determinism

Pin edition, issuer and expiry cut.

# Resource safety

Do not promote expired or missing credentials.

# Errors

CertificationExpired, EvidenceMissing.

# Serialization

Retain opaque credential ref and separate training refs.

# Testing

**Proposed; NotRun.** Training-only and expired certificate do not qualify role.
