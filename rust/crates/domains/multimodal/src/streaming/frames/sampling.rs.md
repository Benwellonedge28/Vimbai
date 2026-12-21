# Ownership

This file owns the sampling contract for Multimodal `streaming/frames`. The planned target `src/streaming/frames/sampling.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 724.

Exact owning design pin: [rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md:724](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md#L724).

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Preserve original authorized bytes and coordinate/time frame; derivatives remain linked. Streaming budgets may pause but must not silently amputate a complete result. For sampling, bind the streaming / frames record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

**File-specific invariant:** Document-frame sampling report metadata identifies a declared source manifest and externally supplied selected frame-reference labels; sampling label cannot redefine required coverage.

# Integration

```text
authorized original media and declared type
   ↓
sampling
   ↓
bounded derivative staging
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible sampling work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingRange`, `UnsupportedType`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `original_revision`, `span_kind`, `chunk_range`, `locale_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M02](../../../MULTIMODAL-ACCEPTANCE-173.md#m02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** A fabricated document review manifest declares P1/P2/P3; selected refs P1/P2 leave P3 unresolved and overall evidence incomplete. No actual sampling or media processing.

Original acceptance trace: `rust/crates/domains/multimodal/MULTIMODAL-ACCEPTANCE-173.md#m02`. This is design qualification only; execution and owner acceptance remain NotRun.
