<!-- Historical ownership evidence reference; planned design only, no implementation claimed. -->

# Ownership

This file owns historical ownership evidence reference at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Retain original owners and reject crossed matches on equal counts.

# Integration

~~~text
Versioned books owner evidence
   ↓
Historical ownership evidence reference
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant evidence evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and historical ownership evidence reference evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteEvidenceEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Retain original owners and reject crossed matches on equal counts. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `evidence.rs`. Tested by `crossed_owners_with_equal_counts_are_refused`.
