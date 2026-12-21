# Ownership

This file owns the local network binding contract for Integrations `offline/local_exchange`. The planned target `src/offline/local_exchange/local_network_binding.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1888.

Exact owning design pin: [rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md:1888](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L1888).

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Resume missing ranges without replaying confirmed rows. Verify mapping and ordered durable checkpoint before activation; restored data is not write authority. For local network binding, record the offline / local exchange fact with effective scope and source edition. A request or transport result cannot advance independent business state.

**File-specific invariant:** Owner-local read/record boundary preserves reported local connection/context observation descriptor and package edition, no network discovery or transfer. Keep original source identities, edition and supplied independent coverage separate from authority, execution or external outcome. No communication or protected data follows a catalogue read.

# Integration

```text
scoped transfer cursor and durable checkpoint
   ↓
local network binding
   ↓
same-scope resume and migration review
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible local network binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RangeMissing`, `CursorStale`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `checkpoint_revision`, `scope_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [I04](../../../INTEGRATIONS-ACCEPTANCE-169.md#i04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two synthetic local exchange records share connectivity label but differ source context IDs and review coverage. Reader no network.

Original acceptance trace: `rust/crates/platform/integrations/INTEGRATIONS-ACCEPTANCE-169.md#i04`. This is design qualification only; execution and owner acceptance remain NotRun.
