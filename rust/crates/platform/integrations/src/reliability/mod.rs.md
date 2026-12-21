# Ownership

This file owns the reliability module surface contract for Integrations `reliability`. The planned target `src/reliability/mod.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 1474.

Exact owning design pin: [rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md:1474](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L1474).

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Resume missing ranges without replaying confirmed rows. Verify mapping and ordered durable checkpoint before activation; restored data is not write authority. Expose the mapped local interfaces: `backpressure_binding.rs`, `circuit_breaker_binding.rs`, `failure_classification.rs`, `provider_unavailability.rs`, `rate_limit_binding.rs`, `recovery/`, `resilience/`, `retry_classification.rs`, `retry_requirements.rs`, `timeout_requirements.rs`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** Reliability façade names the local failure, timeout, policy and reported recovery descriptor contracts, not a scheduler or transport operation by itself. Direct owner-local child contracts: `backpressure_binding.rs.md`, `circuit_breaker_binding.rs.md`, `failure_classification.rs.md`, `provider_unavailability.rs.md`, `rate_limit_binding.rs.md`, `recovery/mod.rs.md`, `resilience/mod.rs.md`, `retry_classification.rs.md`, `retry_requirements.rs.md`, `timeout_requirements.rs.md`.

# Integration

```text
scoped transfer cursor and durable checkpoint
   ↓
reliability module surface
   ↓
same-scope resume and migration review
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible reliability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RangeMissing`, `CursorStale`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `checkpoint_revision`, `scope_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [I04](../../INTEGRATIONS-ACCEPTANCE-169.md#i04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** A synthetic timeout observation references request Q and a recovery report references another request R; view preserves Q unresolved and R separately, no actual retry.

Original acceptance trace: `rust/crates/platform/integrations/INTEGRATIONS-ACCEPTANCE-169.md#i04`. This is design qualification only; execution and owner acceptance remain NotRun.
