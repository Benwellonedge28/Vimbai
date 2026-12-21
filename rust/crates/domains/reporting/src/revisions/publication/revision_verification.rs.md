<!-- Historical edition continuity; planned design only, no implementation claimed. -->

# Ownership

This file owns checking published revision and predecessor binding on authorized reads.

# Does not own

This file does not own live issuance authorization or delivery confirmation.

# Invariants

Supersession adds lineage rather than overwriting evidence. R1 evidence does not qualify R2.

# Integration

~~~text
Issued edition and predecessor refs
   ↓
Historical edition continuity
   ↓
Authorized revision reader
~~~

# Scalability

Verify lineage incrementally.

# Determinism

Pin edition refs and verification policy.

# Resource safety

Scope each read and stop on incomplete lineage.

# Errors

MissingPredecessor differs from RevisionEvidenceMismatch.

# Serialization

Store predecessor ref and verification state separately.

# Testing

**Proposed; NotRun.** R1 remains verifiable; changed R2 never inherits its issuance evidence.
