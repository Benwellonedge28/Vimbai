## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The names of an agreement and its revisions.

# Ownership

This file owns the identity module surface contract in Common Contracts `identity`. Planned Rust target: `src/identity/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at source line 429. This is not an implemented target at the pin.

Exact planned placement: [pinned master](../../CONTRACTS-DESIGN.md) at source line 429; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `agreement_id`, `amendment_id`, `clause_id`, `condition_id`, `contract_id`, `contract_namespace`, `contract_revision_id`, `contract_type_id`, `covenant_id`, `external_identifier`, `identity_validation`, `obligation_id`, `right_id`, `source_identifier`, `term_id`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Reconciliation rule: Contract identity metadata binds source edition and stable reference without implying accepted terms or agreement state. Direct child contracts: `agreement_id.rs`, `amendment_id.rs`, `clause_id.rs`, `condition_id.rs`, `contract_id.rs`, `contract_namespace.rs`, `contract_revision_id.rs`, `contract_type_id.rs`, `covenant_id.rs`, `external_identifier.rs`, `identity_validation.rs`, `obligation_id.rs`, `right_id.rs`, `source_identifier.rs`, `term_id.rs`.

# Integration

```text
Qualified record identity producers
   ↓
identity module surface
   ↓
Contract identity resolution
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid identity records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by owner namespace, exact revision and stable structure or party ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded immutable references and keep scoped data out of logs.

# Errors

Use typed ScopeMismatch / IdCollision / UnsupportedSchema / MissingEvidence outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `namespace`, `scoped_id`, `revision`, `source_ref`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Two records share contract label C but differ edition and ID; read view preserves both distinct identity tuples.

See [D145-A](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-a) (NotRun). Use matching display labels and wrong source edition/party; reject without mutation. Include one explicit violation of the file-level invariant and compare scoped outcomes.
