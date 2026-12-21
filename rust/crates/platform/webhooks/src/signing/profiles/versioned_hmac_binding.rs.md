<!-- Versioned Hmac Binding completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the versioned hmac binding contract for Webhooks `signing/profiles`. The pinned owner design declares `src/signing/profiles/versioned_hmac_binding.rs` at line 957.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Keep immutable source ID, scope and version. Use approved integrity and authentication library interfaces only, with restricted payload projection; validation does not make receiver processing true. For versioned hmac binding, record the signing / profiles fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
qualified source event and permitted recipient projection
   ↓
Versioned Hmac Binding completeness evidence
   ↓
approved transport boundary
~~~

# Scalability

No semantic limit is imposed on eligible versioned hmac binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EnvelopeInvalid`, `SchemaUnsupported`, `ProjectionDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `envelope_version`, `recipient_scope`, `payload_edition`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. One permitted event includes internal metadata outside the approved projection. Serialize only approved fields and keep immutable original event reference. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `envelope_version`, `payload_edition`, `evidence_ref` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
