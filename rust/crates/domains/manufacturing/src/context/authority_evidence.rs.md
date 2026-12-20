<!-- Versioned authority binding; planned design only, no implementation claimed. -->

# Ownership

This file owns reference to qualified action grant.

# Does not own

This file does not own approval policy evaluation.

# Invariants

An old approval must not qualify a changed request.

# Integration

~~~text
Approval owner
   ↓
Versioned authority binding
   ↓
Release admission
~~~

# Scalability

Fetch only requested evidence refs.

# Determinism

Pin action, scope, digest and effective cut.

# Resource safety

Refuse incomplete proofs.

# Errors

EvidenceMissing, ScopeChanged.

# Serialization

Encode grant reference and qualified intent digest.

# Testing

**Proposed; NotRun.** Approve V1 and alter scope V2; admission denied.
