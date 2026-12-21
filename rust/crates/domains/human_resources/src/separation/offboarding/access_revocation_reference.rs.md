<!-- Independent exit access proof; planned design only, no implementation claimed. -->

# Ownership

This file owns bind qualified access owner result.

# Does not own

This file does not own revoking credentials directly or paying worker.

# Invariants

Actual exit alone does not qualify revocation; require proof for exact worker and access scope.

# Integration

~~~text
Effective exit and access owner receipt
   ↓
Independent exit access proof
   ↓
Offboarding check
~~~

# Scalability

Lookup original scope by on-demand proof.

# Determinism

Pin source and target identity epochs.

# Resource safety

Keep restricted access details out of public output.

# Errors

RevocationUnverified and SubjectMismatch.

# Serialization

Separate exit and access owner references.

# Testing

**Proposed; NotRun.** Remove proof and retain incomplete access condition.
