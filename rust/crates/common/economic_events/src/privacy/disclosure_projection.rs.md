<!-- Minimum event disclosure; planned design only, no implementation claimed. -->

# Ownership

This file owns projecting only currently authorized evidence fields.

# Does not own

This file does not own granting access or publishing entire evidence.

# Invariants

Wrong-Book data is withheld. An opaque identifier is permitted only when that field is expressly authorized.

# Integration

~~~text
Scoped evidence and current permission
   ↓
Minimum event disclosure
   ↓
Authorized event view
~~~

# Scalability

Stream scoped fields and recheck at resume.

# Determinism

Pin observed authority and projection edition.

# Resource safety

Do not echo restricted data in errors.

# Errors

StaleAuthority and EvidenceUnavailable differ internally.

# Serialization

Record typed redaction separately from absence where permitted.

# Testing

**Proposed; NotRun.** A permitted minimum view can expose opaque beneficiary ref; denied view exposes none.
