<!-- Cost reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns Cost reconciliation read model and evidence qualification only.

# Does not own

This file does not own Trade or payment execution, applications for funds, final regulatory decision, external submission, or source mutations.

# Invariants

Reconcile qualified fee and transactional cost references to exact dated flows rather than a modeled default.

# Integration

~~~text
Qualified owner scope, instrument/position identity and existing observations
   ↓
Cost reconciliation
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

**Proposed; NotRun.** **Observed acquisition, settlement and costs (NotRun).** Record externally confirmed execution for ten units at USD4 plus independently assessed USD2 fee. Custody confirms only six units delivered; preserve ten executed, six confirmed delivered and four unresolved. A cash confirmation cannot resolve the missing units. Retrying the same original trade does not duplicate execution. Accounting-recognized basis and posting require separate receipts; Investment sends neither trades nor money. Additional module case: IR71-06 (NotRun): Two otherwise equal input series have different contribution timing and fee treatment. Expected: Performance must retain declared method, exact flows and period; results do not substitute TWR for MWR or gross for net.
