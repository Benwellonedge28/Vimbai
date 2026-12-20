<!-- Exact mandate approval lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns check current signed transition scope and unresolved obligations.

# Does not own

This file does not own automatically adopting revised mandate.

# Invariants

Changing merger proposal after approved scope requires new qualified decision, no handoff of outstanding responsibilities.

# Integration

~~~text
Approved original mandate and changed proposal revision
   ↓
Exact mandate approval lineage
   ↓
Department restructuring
~~~

# Scalability

Resolve approved outcome per exact version.

# Determinism

Pin semantic digest and actor validity.

# Resource safety

Do not apply generic approval to new scope.

# Errors

ApprovalBasisMismatch.

# Serialization

Retain two scoped versions and decision histories.

# Testing

**Proposed; NotRun.** Change proposal after approval and verify no successor effect.
