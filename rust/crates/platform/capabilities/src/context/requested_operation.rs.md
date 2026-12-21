<!-- Operation identity for evidence lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns operation identity for evidence lookup at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Recover only original owner result after reply loss.

# Integration

~~~text
Versioned capabilities owner evidence
   ↓
Operation identity for evidence lookup
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant requested operation evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and operation identity for evidence lookup evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteRequestedOperationEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Recover only original owner result after reply loss. Verify no new execution or external publication.
