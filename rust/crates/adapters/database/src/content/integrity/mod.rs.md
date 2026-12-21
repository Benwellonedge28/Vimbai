# Ownership

This file owns the planned `src/content/integrity/mod.rs` responsibility from the [Database design](../../../DATABASE-DESIGN.md). Verify actual reopened bytes and inventory against the authorized expected digest and length; metadata equality alone is insufficient.

No implementation file exists at this planned path at the baseline.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 1962; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Verify actual reopened bytes and inventory against the authorized expected digest and length; metadata equality alone is insufficient. Bind authorized scope and the applicable `ContentId, EncodingRevision, GenerationId, ByteCount, Cutoff` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Integrity evidence binds exact content revision rather than filename or size alone. Direct child contracts: `checksum_binding.rs`, `content_verification.rs`, `missing_content.rs`, `orphan_content.rs`.

# Integration

```text
Approved typed record or snapshot stream
   ↓
Database adapter content/integrity/mod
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

File-specific proposed acceptance (NotRun): Two same-size abstract payloads have distinct supplied checksums; expect mismatch evidence.

Run [DB110-03](../../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-03) plus positive/negative checks on the module rule: Verify actual reopened bytes and inventory against the authorized expected digest and length; metadata equality alone is insufficient. Verify exact expected scope and effects. New behavior remains NotRun.
