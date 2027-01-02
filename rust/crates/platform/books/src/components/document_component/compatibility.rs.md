<!-- Historical document reader compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns historical document reader compatibility at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

A distinct Company cannot retrieve an old Hustle document by label alone.

# Integration

~~~text
Versioned books owner evidence
   ↓
Historical document reader compatibility
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant compatibility evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and historical document reader compatibility evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteCompatibilityEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: A distinct Company cannot retrieve an old Hustle document by label alone. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `compatibility.rs`. Tested by `a_label_in_another_book_finds_nothing`.
