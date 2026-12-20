<!-- Disposition request versus deletion evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns recording attributable retention/hold/deletion status linked to the original request.

# Does not own

This file does not own deciding retention obligations or deleting records.

# Invariants

An active hold keeps the request Held; revoked consent ends disclosure but does not alter historical consent evidence.

# Integration

~~~text
Request, owner retention decision and qualified disposition receipt
   ↓
Disposition request versus deletion evidence
   ↓
Authorized privacy case reader
~~~

# Scalability

Page by original operation and retention scope.

# Determinism

Pin hold and qualified deletion receipts independently.

# Resource safety

Suppress identifying fields outside approved viewing scope.

# Errors

Held, UnverifiedDisposition and ConfirmedDeletion differ.

# Serialization

Store original request, hold and actual receipt refs separately.

# Testing

**Proposed; NotRun.** Record deletion under active hold; do not report deleted or serve consent revoked data.
