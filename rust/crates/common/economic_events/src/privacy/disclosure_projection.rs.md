## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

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
