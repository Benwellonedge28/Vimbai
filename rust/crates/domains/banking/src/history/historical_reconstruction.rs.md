<!-- Historical reconstruction; planned design only, no implementation claimed. -->

# Ownership

This file owns Reconstruct by time and source-account joins.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Source mismatch fails even when reconstructed total matches.

# Integration

~~~text
Qualified original bank evidence, authenticated review metadata and authorized scope
   ↓
Historical reconstruction
   ↓
Authorized scoped administrative and advisory evidence consumers
~~~

# Scalability

Stream source rows in pinned-cut order; expose coverage independently of numeric output.

# Determinism

Preserve exact Money, evidence roles, source revision, owner scope and stable ordering.

# Resource safety

Bound input pages and retained evidence by policy; scoped reads never authorize writes.

# Errors

ScopeMismatch, EvidenceIncomplete, VersionConflict or NotEvaluated.

# Serialization

Encode distinct original IDs, exact typed amounts, timestamps and status qualifiers.

# Testing

**Proposed; NotRun.** **NotRun.** Two historical feeds total the same amount but map to different accounts. Cutover blocks on original identity mismatch, while legacy reads stay unchanged. Module-specific expected behavior: Source mismatch fails even when reconstructed total matches.
