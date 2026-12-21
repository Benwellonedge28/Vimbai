<!-- Cash flow impact; planned design only, no implementation claimed. -->

# Ownership

This file owns Cash flow impact read model and evidence qualification only.

# Does not own

This file does not own Trade or payment execution, applications for funds, final regulatory decision, external submission, or source mutations.

# Invariants

Project dated scenario-only borrower-side movements, with separate official receipts at observation cut.

# Integration

~~~text
Qualified model basis, exact source assumptions and owner evidence
   ↓
Cash flow impact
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

**Proposed; NotRun.** USD100 verified, USD40 already committed and USD50 forecast income yields USD60 verified uncommitted, not USD110. Additional module case: BT77-13 (NotRun): Prepare a forecast from USD 100 verified opening cash and a USD 30 uncollected invoice. Expected: Report verified actual 100 and projected 130 only in the stated collection scenario; do not recognize income or increase actual availability. BT77-14 (NotRun): Compare borrowing plans with equal installments but different fee timing and an unspecified early settlement charge. Expected: Return versioned separate scenarios with an explicit missing-charge limitation, no provider approval or automatic instruction.
