<!-- Share split application; planned design only, no implementation claimed. -->

# Ownership

This file owns Share split application read model and evidence qualification only.

# Does not own

This file does not own Trade or payment execution, applications for funds, final regulatory decision, external submission, or source mutations.

# Invariants

Conserve economically corresponding lots and exact rational split with residual policy; carry prior holding history.

# Integration

~~~text
Qualified owner scope, instrument/position identity and existing observations
   ↓
Share split application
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

**Proposed; NotRun.** **Observed acquisition, settlement and costs (NotRun).** Record externally confirmed execution for ten units at USD4 plus independently assessed USD2 fee. Custody confirms only six units delivered; preserve ten executed, six confirmed delivered and four unresolved. A cash confirmation cannot resolve the missing units. Retrying the same original trade does not duplicate execution. Accounting-recognized basis and posting require separate receipts; Investment sends neither trades nor money. Additional module case: IR71-02 (NotRun): A disposition of 3 units is recorded against a specific 10-unit lot, then imported twice. Expected: Record one disposition, same residual 7 units and original cost basis evidence; wrong lot collisions are held.
