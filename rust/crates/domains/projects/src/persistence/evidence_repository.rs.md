<!-- Deliverable-scoped evidence retention; planned design only, no implementation claimed. -->

# Ownership

This file owns retain versioned proof references for authorized reads.

# Does not own

This file does not own verifying posting based on manifests.

# Invariants

Equal file count with wrong deliverable edition must not qualify acceptance.

# Integration

~~~text
Manifest and target deliverable revision
   ↓
Deliverable-scoped evidence retention
   ↓
Evidence validator
~~~

# Scalability

Index records to original owners.

# Determinism

Pin exact references/digests not names.

# Resource safety

Do not resolve restricted content in errors.

# Errors

EvidenceRevisionMismatch.

# Serialization

Store scope, proof ref and file role.

# Testing

**Proposed; NotRun.** Restore same count with one revision swap, qualification fails.
