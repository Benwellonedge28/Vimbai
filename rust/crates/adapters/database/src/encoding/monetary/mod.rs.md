# Ownership

This file owns the planned `src/encoding/monetary/mod.rs` responsibility from the [Database design](../../../DATABASE-DESIGN.md). Preserve canonical Common amount, currency and precision; reject a lossy provider mapping before write.

No implementation file exists at this planned path at the baseline.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 1164; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Preserve canonical Common amount, currency and precision; reject a lossy provider mapping before write. Bind authorized scope and the applicable `ContentId, EncodingRevision, GenerationId, ByteCount, Cutoff` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Exact amount and currency identity round trip without precision loss or implicit conversion. Direct child contracts: `currency_reference.rs`, `decimal_decoding.rs`, `decimal_encoding.rs`, `legacy_numeric_conversion.rs`, `monetary_verification.rs`, `money_binding.rs`.

# Integration

```text
Approved typed record or snapshot stream
   ↓
Database adapter encoding/monetary/mod
   ↓
Verified bytes or exact decoded data
```

Unsupported semantically important capability must be refused or use a separately approved equivalent path; preserve legacy routes until parity is verified.

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `IntegrityMismatch, UnsupportedPrecision or IncompleteStream` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `ContentId, EncodingRevision, GenerationId, ByteCount, Cutoff` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

File-specific proposed acceptance (NotRun): Round-trip synthetic 12345678901234567890.12001 USD and 0 EUR; expect exact decimal and currency.

Run [DB110-03](../../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-03) plus positive/negative checks on the module rule: Preserve canonical Common amount, currency and precision; reject a lossy provider mapping before write. Verify exact expected scope and effects. New behavior remains NotRun.
