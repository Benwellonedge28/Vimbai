<!-- Fence liability scope; planned design only, no implementation claimed. -->

# Ownership

This file owns scope validation before liability resolution.

# Does not own

This file does not own Book or identity lifecycle.

# Invariants

A confirmation must match owning Book and obligation; unscoped IDs cannot be admitted

# Integration

~~~text
Book authorization
   ↓
Fence liability scope
   ↓
Liability register
~~~

# Scalability

Partition by tenant and Book with scoped indexes

# Determinism

Input scope resolved independently of display labels

# Resource safety

Do not expose foreign record details

# Errors

ScopeMismatch without financial mutation

# Serialization

TenantId, BookId, ObligationId and evidence issuer

# Testing

**Proposed; NotRun.** Retarget L1 receipt to another Book; original stays unchanged.
