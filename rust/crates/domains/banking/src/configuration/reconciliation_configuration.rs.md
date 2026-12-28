<!-- Reconciliation configuration; planned design only, no implementation claimed. -->

# Ownership

This file owns Reconciliation configuration read model and evidence qualification only.

# Does not own

This file does not own Trade or payment execution, applications for funds, final regulatory decision, external submission, or source mutations.

# Invariants

Keep aliases, historic account revisions and authorized roles separately; matching labels never join accounts. A relationship, identifier or bank connection does not grant permission to move funds or establish compliance. Reconciliation configuration binds exact amounts, sign, currency, original account and both source IDs. Resolve through qualified evidence or expose residual and unresolved candidates.

# Integration

~~~text
Original authorized scoped bank observations and review metadata
   ↓
Reconciliation configuration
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

**Proposed; NotRun.** Two Books contain the same masked display account and provider name. Neither mapping can resolve through the other Book; account rename preserves prior linkage. Additional module case: Reconciliation configuration: Reuse the display alias on a second scoped account. Expected: Keep aliases, historic account revisions and authorized roles separately; matching labels never join accounts. A relationship, identifier or bank connection does not grant permission to move funds or establish compliance. Reconciliation configuration binds exact amounts, sign, currency, original account and both source IDs. Resolve through qualified evidence or expose residual and unresolved candidates. No independently authoritative financial effect is emitted.
