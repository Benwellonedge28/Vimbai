<!-- Dividend application; planned design only, no implementation claimed. -->

# Ownership

This file owns Dividend application read model and evidence qualification only.

# Does not own

This file does not own Trade or payment execution, applications for funds, final regulatory decision, external submission, or source mutations.

# Invariants

Bind the already observed entitlement/payment evidence by original action; announcement is not receipt.

# Integration

~~~text
Qualified owner scope, instrument/position identity and existing observations
   ↓
Dividend application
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

**Proposed; NotRun.** **Observed acquisition, settlement and costs (NotRun).** Record externally confirmed execution for ten units at USD4 plus independently assessed USD2 fee. Custody confirms only six units delivered; preserve ten executed, six confirmed delivered and four unresolved. A cash confirmation cannot resolve the missing units. Retrying the same original trade does not duplicate execution. Accounting-recognized basis and posting require separate receipts; Investment sends neither trades nor money. Additional module case: Dividend application: Keep six independently delivered units of ten executed; add a cash receipt without confirming the other four. Expected: Bind the already observed entitlement/payment evidence by original action; announcement is not receipt. No independently authoritative financial effect is emitted.
