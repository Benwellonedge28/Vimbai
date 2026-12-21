<!-- Catalogue snapshot provider; planned design only, no implementation claimed. -->

# Ownership

This file owns Pin authorized view snapshot for paged reads.

# Does not own

This file does not own Access grants or external data publication.

# Invariants

Cursor cannot keep delivering after permission revoked

# Integration

~~~text
Catalogue snapshot storage and Access Control
   ↓
Catalogue snapshot provider
   ↓
Listing and export
~~~

# Scalability

Bound each page while supporting 501 plus records

# Determinism

Cursor binds cut, sort order and visible scope

# Resource safety

Cancel reads and redact restricted keys after revocation

# Errors

Distinguish expired snapshot from denied access

# Serialization

Version, scope, cut and cursor

# Testing

**Proposed; NotRun.** Two-page 501 list revoked midway never claims full verification
