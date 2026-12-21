# Ownership

This file owns the planned `src/encoding/mod.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Coordinate lossless versioned encoders and explicit incompatible results; no adapter-owned interpretation of amounts and dates.

No implementation file exists at this planned path at the baseline. [amounts.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/amounts.rs) uses Common Money and emits exact decimal strings on the wire. Keep this wire contract through staged migration.

Exact planned location: [pinned master](../../DATABASE-DESIGN.md) line 1158; design only, not implementation or execution evidence.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Coordinate lossless versioned encoders and explicit incompatible results; no adapter-owned interpretation of amounts and dates. Bind authorized scope and the applicable `ContentId, EncodingRevision, GenerationId, ByteCount, Cutoff` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Require version and field representation to qualify before round-trip; provider choice must not transform the canonical type. Exact direct child contracts: `binary/mod.rs`, `canonical_binding.rs`, `encoding_context.rs`, `encoding_revision.rs`, `identifiers/mod.rs`, `monetary/mod.rs`, `quantities/mod.rs`, `structured/mod.rs`, `temporal/mod.rs`.

# Integration

```text
Approved typed record or snapshot stream
   ↓
Database adapter encoding/mod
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

File-specific proposed acceptance (NotRun): Encode decimal 99.0001 and separate absent field against declared version E2; decoder supporting only E1 rejects without rounding or substituting zero.

Run [DB110-03](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-03) plus positive/negative checks on the module rule: Coordinate lossless versioned encoders and explicit incompatible results; no adapter-owned interpretation of amounts and dates. Verify exact expected scope and effects. New behavior remains NotRun.
