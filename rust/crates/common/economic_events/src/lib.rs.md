## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The crate root. An event says what happened: who took part, what moved, when it happened and when it became known. It does not say how to record it, and nothing here posts. A missing amount is not zero, money and goods are separate legs, and a correction is a new event. Its first user is a sale recorded as events before it is posted, in `rust/crates/platform/books/src/configuration/economic_events.rs`.

# Ownership

This file owns the lib contract in Economic Events `src`. Planned Rust target: `src/lib.rs`. See pinned [Economic Events design](../ECONOMIC-EVENTS-DESIGN.md) at source line 401. This is not an implemented target at the pin.

Exact planned placement: [pinned master](../ECONOMIC-EVENTS-DESIGN.md) at source line 401; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners.

# Invariants

Expose pure consumer-independent event values/validation; no persistence, transport, Accounting or operational instructions. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

Reconciliation rule: The economic-event facade preserves typed source event identity, edition and recorded evidence status separately from any financial effect or operational instruction. Named direct root contracts: `classification/mod.rs`, `commitments/mod.rs`, `compatibility/mod.rs`, `composition/mod.rs`, `consideration/mod.rs`, `corrections/mod.rs`, `diagnostics/mod.rs`, `effects/mod.rs`, `error.rs`, `events/mod.rs`, `evidence/mod.rs`, `foundation/mod.rs`, `historical/mod.rs`, `identity/mod.rs`, `integrity/mod.rs`, `interoperability/mod.rs`, `lifecycle/mod.rs`, `measurements/mod.rs`, `participants/mod.rs`, `perspectives/mod.rs`, `privacy/mod.rs`, `provenance/mod.rs`, `registry/mod.rs`, `relationships/mod.rs`, `resources/mod.rs`, `semantics/mod.rs`, `temporal/mod.rs`, `updates/mod.rs`, `validation/mod.rs`.

# Integration

```text
Scoped domain event producers
   ↓
lib
   ↓
Economic Events public value interfaces
```

Use explicit approved inputs and preserve qualification and source identity separately. A message acknowledgement proves neither occurrence nor applied domain outcome.

# Scalability

No semantic limit is imposed on valid src records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by scope, original event identity, effective and recorded edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate exact typed fields and scope before allocating or publishing; keep source references bounded.

# Errors

Use typed InvalidIdentity / ScopeMismatch / UnsupportedType / InvalidTime outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `scope`, `contract_version`, `definition_ref`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Synthetic event records share display label E but distinct source namespaces and reference editions; return both typed metadata records without inferred acceptance, settlement or posting.

See [D141-A](../ECONOMIC-EVENTS-ACCEPTANCE-141.md#d141-a) (NotRun). Hold labels or apparent amounts equal while changing authoritative identities; reject mismatched scope. Include one explicit violation of the file-level invariant and compare scoped outcomes.
