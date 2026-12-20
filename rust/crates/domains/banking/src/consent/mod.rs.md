# Ownership

This file owns bank connector read admission for the current scoped consent reference.

# Does not own

This file does not own issuing grants, ingestion or provider scheduling.

# Invariants

A staged import does not keep valid read permission across consent revocation.

# Integration

~~~text
staged operation and current scope evidence
   ↓
consent gate
   ↓
connector read port
~~~

# Scalability

Configure in-flight read budgets without semantic account limits.

# Determinism

Compare exact requested scope, revision and effective epoch for a fixed admission decision.

# Resource safety

Refuse before decoding cached material or invoking a connector when consent is revoked.

# Errors

Return ConsentRevoked without account metadata.

# Serialization

Keep operation_id, scope_ref and consent_revision as private evidence; no raw account data in rejection.

# Testing

Proposed; NotRun. Revoke consent before resuming a staged import. Connector and cached data access counts remain zero and account metadata is absent.

Provenance: pinned owner source, line 1132; original design case `rust/crates/domains/banking/BANKING-ACCEPTANCE-157.md#G`.
