<!-- Declared versus measured media metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns binding media assertion and measured artifact facts to revision.

# Does not own

This file does not own rendering content or qualifying payment.

# Invariants

Filename extension and user-provided type are not measured evidence.

# Integration

~~~text
Scoped file verification port
   ↓
Declared versus measured media metadata
   ↓
Preview eligibility
~~~

# Scalability

Validate bounded metadata independently of rendering.

# Determinism

Pin measurement source and edition.

# Resource safety

Do not process unmanaged external links or unverified payload for this projection.

# Errors

UnsupportedMedia differs from MissingByteProof.

# Serialization

Carry declared type, qualified measured type and artifact reference.

# Testing

**Proposed; NotRun.** An image suffix alone does not certify a valid image.
