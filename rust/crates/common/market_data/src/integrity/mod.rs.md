# Ownership

This file owns the integrity module surface contract for Market Data `integrity`. The planned target `src/integrity/mod.rs` appears in the [pinned master](../../MARKET-DATA-DESIGN.md) at source line 1008.

Exact planned placement: [pinned master](../../MARKET-DATA-DESIGN.md) at source line 1008; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own valuation, accounting, identity, trading execution, custody or transport implementation. It does not manufacture missing quotes.

# Invariants

Preserve raw units, provenance and quality; high/low ordering, quote-side meaning and valid currency must be checked before promoting. No quote implies execution or settlement. Expose only the mapped local interfaces: `canonical_representation.rs`, `digest_reference.rs`, `manifest_validation.rs`, `signature_envelope.rs`, `verifier.rs`. Importing the module makes no provider call and records no financial effect.

Reconciliation rule: Market-data integrity view preserves independent external evidence observations and dataset version rather than qualifying a quote by display shape. Direct child contracts: `canonical_representation.rs`, `digest_reference.rs`, `manifest_validation.rs`, `signature_envelope.rs`, `verifier.rs`.

# Integration

```text
raw finite market observations and approved feed schema
   ↓
integrity module surface
   ↓
qualified observation store and valuation inputs
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible integrity module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidObservation`, `DuplicateConflict`, `UnknownUnits`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `observed_at`, `quote_currency`, `lot_unit`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An imported dataset is parseable but one required owner grade unavailable; report parseable and evidence incomplete independently.

Apply [M02](../../MARKET-DATA-ACCEPTANCE-166.md#m02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
