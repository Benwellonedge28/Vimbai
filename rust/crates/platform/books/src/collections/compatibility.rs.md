<!-- Profile collections boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns profile collections boundary at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

A new Company context does not inherit Sole Trader collection contents.

# Integration

~~~text
Versioned books owner evidence
   ↓
Profile collections boundary
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant compatibility evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and profile collections boundary evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteCompatibilityEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: A new Company context does not inherit Sole Trader collection contents. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `compatibility.rs`. Tested by `a_new_company_starts_empty`.
