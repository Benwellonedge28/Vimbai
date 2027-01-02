<!-- Historical relationship evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns historical relationship evidence at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

A new Company relation does not transfer predecessor liabilities or membership.

# Integration

~~~text
Versioned books owner evidence
   ↓
Historical relationship evidence
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant evidence evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and historical relationship evidence evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteEvidenceEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: A new Company relation does not transfer predecessor liabilities or membership. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `evidence.rs`. Tested by `a_successor_company_takes_nothing_by_relation`.
