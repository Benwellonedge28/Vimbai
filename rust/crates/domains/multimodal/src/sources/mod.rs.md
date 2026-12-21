# Ownership

This file owns the sources module surface contract for Multimodal `sources`. The planned target `src/sources/mod.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 538.

Exact owning design pin: [rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md:538](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md#L538).

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Receive, accepted capture, provider observation, completed review and independent posting are distinct. Providers are approved typed sources; user-controlled content is inert, not operational instructions. Expose only the mapped local interfaces: `camera/`, `databases/`, `descriptor.rs`, `discovery.rs`, `filesystem/`, `manual/`, `microphone/`, `network/`, `permissions.rs`, `radio_frequency/`, `registry.rs`, `scanner/`, `screen/`, `sensors/`. Importing starts neither processing nor financial effects.

**File-specific invariant:** Expose exactly these owner-local direct contracts: registry.rs, descriptor.rs, discovery.rs, permissions.rs, camera/mod.rs, scanner/mod.rs, microphone/mod.rs, screen/mod.rs, filesystem/mod.rs, network/mod.rs, sensors/mod.rs, radio_frequency/mod.rs, databases/mod.rs, manual/mod.rs; closure is a declared interface relation, not an access grant, operation trigger, provider qualification or proof of owner effect. Direct owner-local child contracts: `camera/mod.rs.md`, `databases/mod.rs.md`, `descriptor.rs.md`, `discovery.rs.md`, `filesystem/mod.rs.md`, `manual/mod.rs.md`, `microphone/mod.rs.md`, `network/mod.rs.md`, `permissions.rs.md`, `radio_frequency/mod.rs.md`, `registry.rs.md`, `scanner/mod.rs.md`, `screen/mod.rs.md`, `sensors/mod.rs.md`.

# Integration

```text
authorized capture intent and typed provider contract
   ↓
sources module surface
   ↓
scoped intake and reviewer projection
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible sources module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProviderUnavailable`, `UnsupportedModality`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_id`, `modality_kind`, `provider_edition`, `source_ref`, `coverage_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M01](../../MULTIMODAL-ACCEPTANCE-173.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** An inert interface catalogue for src/sources declares all 14 direct contracts except manual/mod.rs. Mark incomplete until the missing descriptor is present; closure does not execute any operation.

Original acceptance trace: `rust/crates/domains/multimodal/MULTIMODAL-ACCEPTANCE-173.md#m01`. This is design qualification only; execution and owner acceptance remain NotRun.
