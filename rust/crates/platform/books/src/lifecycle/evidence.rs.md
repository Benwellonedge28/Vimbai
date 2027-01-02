<!-- Lifecycle transition provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns lifecycle transition provenance for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Preserve exact parent Book and owner decision.

# Integration

~~~text
Scoped lifecycle transition provenance evidence
   ↓
Lifecycle transition provenance
   ↓
Book view restricted to lifecycle transition provenance
~~~

# Scalability

Load only the required keyed lifecycle transition provenance rows at the requested cutoff.

# Determinism

Pin scope and version for lifecycle transition provenance and retain old Book revisions.

# Resource safety

Do not expose lifecycle transition provenance rows from a foreign Book or act on missing evidence.

# Errors

MissingEvidenceEvidence, WrongBook.

# Serialization

Version lifecycle transition provenance with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** A new Company view cannot claim original Sole Trader membership.

## As built, 2027-01-02

Built in `evidence.rs`. Tested by `a_later_decision_keeps_the_earlier_one`.
