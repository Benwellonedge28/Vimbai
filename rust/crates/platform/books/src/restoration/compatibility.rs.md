<!-- Restoration view compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns restoration view compatibility at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Allow only supported scoped historical reads after revocation check.

# Integration

~~~text
Versioned books owner evidence
   ↓
Restoration view compatibility
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant compatibility evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and restoration view compatibility evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteCompatibilityEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Allow only supported scoped historical reads after revocation check. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `compatibility.rs`. Tested by `a_removed_member_cannot_read_an_old_backup`.
