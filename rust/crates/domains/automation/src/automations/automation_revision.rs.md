<!-- Exact draft revision lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns retain changed R2 as independent review candidate.

# Does not own

This file does not own reusing R1 approval or revealing protected input.

# Invariants

R1 signed draft never qualifies R2; revoked recipient blocks disclosure.

# Integration

~~~text
Prior draft and changed proposal
   ↓
Exact draft revision lineage
   ↓
Automation review
~~~

# Scalability

Index by automation identity and revision.

# Determinism

Use digest and immutable prior edition.

# Resource safety

Leave draft inert until new scoped qualification.

# Errors

ApprovalSuperseded, RecipientRevoked.

# Serialization

Keep predecessor and review decision proofs.

# Testing

**Proposed; NotRun.** Change draft after signoff; no dispatch.
