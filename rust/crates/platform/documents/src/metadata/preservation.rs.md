<!-- Preservation observation scope; planned design only, no implementation claimed. -->

# Ownership

This file owns linking retained artifact and verified preservation evidence.

# Does not own

This file does not own retention approval or activating restore.

# Invariants

Manifest-only records do not certify archived bytes; derivative and original identities stay separate.

# Integration

~~~text
Archive verification evidence
   ↓
Preservation observation scope
   ↓
Preservation status reader
~~~

# Scalability

Page evidence and stream verification inputs.

# Determinism

Freeze original and derivative scope.

# Resource safety

Do not automatically delete or release artifacts.

# Errors

ArchiveIncomplete differs from VerifiedArtifact.

# Serialization

Store archival item, qualified revision and evidence reference.

# Testing

**Proposed; NotRun.** Manifest without verified bytes stays incomplete.
