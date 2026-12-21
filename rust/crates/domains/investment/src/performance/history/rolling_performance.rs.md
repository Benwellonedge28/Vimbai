<!-- Rolling performance; planned design only, no implementation claimed. -->

# Ownership

This file owns Rolling performance read model and evidence qualification only.

# Does not own

This file does not own Trade or payment execution, applications for funds, final regulatory decision, external submission, or source mutations.

# Invariants

Require complete compatible windows or explicitly mark gaps, not substitute zero returns.

# Integration

~~~text
Qualified owner scope, instrument/position identity and existing observations
   ↓
Rolling performance
   ↓
Authorized scoped evidence consumers, advisory planning and independent review
~~~

# Scalability

Read pinned, scoped ranges with stable ordered keys; bound resources, expose partial coverage and retain cut in continuation.

# Determinism

Identify exact original subject, owner, typed Money/units, observation role, effective and recorded cuts, and rule edition.

# Resource safety

Safe Rust only, with checked arithmetic and resource budgets; no credential handling or effects from read paths.

# Errors

ScopeMismatch, EvidenceIncomplete, UnsupportedEdition, or SourceRevisionConflict.

# Serialization

Serialize original scoped IDs, source cut and independent status roles; absence, explicit zero and unknown differ.

# Testing

**Proposed; NotRun.** **Return and exposure coverage (NotRun).** Replay legacy advisory response with fixed 8% fund return and 2% tracking error unchanged. It does not qualify as measured. Qualified case: beginning fair value USD100, independently confirmed end USD110, no flows, same currency and approved period method yields 10%; removing end evidence yields unavailable, not 8%, 0% or 10%. Holding ZWG with no valid FX is shown separately rather than combined. Additional module case: Rolling performance: Remove the end-value confirmation without changing original amounts. Expected: Require complete compatible windows or explicitly mark gaps, not substitute zero returns. No independently authoritative financial effect is emitted.
