## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

# Ownership

This file owns the signature reference contract in Economic Events `integrity`. Planned Rust target: `src/integrity/signature_reference.rs`. See pinned [Economic Events design](../../ECONOMIC-EVENTS-DESIGN.md) at source line 1021. This is not an implemented target at the pin.

Exact planned placement: [pinned master](../../ECONOMIC-EVENTS-DESIGN.md) at source line 1021; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners.

# Invariants

Store opaque approved signature/issuer metadata and verifier result, not keys. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

Reconciliation rule: Economic event evidence metadata retains stable owner-issued reference ID and event edition independently of actual financial effect.

# Integration

```text
Approved records and established verifier
   ↓
signature reference
   ↓
Artifact integrity results
```

Use explicit approved inputs and preserve qualification and source identity separately. A message acknowledgement proves neither occurrence nor applied domain outcome.

# Scalability

No semantic limit is imposed on valid integrity records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified source edition, evidence identity and permitted purpose. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Retain scoped opaque references and approved projections. Do not expose private values via diagnostics or lookup errors.

# Errors

Use typed DisclosureDenied / EvidenceUnavailable / IntegrityMismatch / OwnerMismatch outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `artifact_ref`, `canonical_profile`, `digest_ref`, `signature_ref`, `verification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Synthetic event E version 2 carries opaque signature reference S for version 1; show S older edition and current evidence unresolved.

See [D141-E](../../ECONOMIC-EVENTS-ACCEPTANCE-141.md#d141-e) (NotRun). Use valid unrelated evidence and check both semantic denial and privacy-safe reporting. Include one explicit violation of the file-level invariant and compare scoped outcomes.
