<!-- Withdrawn edition history read; planned design only, no implementation claimed. -->

# Ownership

This file owns withdrawn edition history read at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Historical record remains inspectable under current authority.

# Integration

~~~text
Versioned reference-data owner evidence
   ↓
Withdrawn edition history read
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant withdrawals evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and withdrawn edition history read evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteWithdrawalsEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Historical record remains inspectable under current authority. Verify no new execution or external publication.
