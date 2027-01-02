<!-- Component compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns component compatibility at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Same-owner Hustle profile change keeps old versions and old history traceable.

# Integration

~~~text
Versioned books owner evidence
   ↓
Component compatibility
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant compatibility evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and component compatibility evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteCompatibilityEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Same-owner Hustle profile change keeps old versions and old history traceable. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `compatibility.rs`. Tested by `a_hustle_that_becomes_a_sole_trader_keeps_its_old_versions`.
