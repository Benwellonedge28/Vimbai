# Ownership

This file owns the scope isolation contract for Reference Data `security`. The planned target `src/security/scope_isolation.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 2026.

Exact owning design pin: [rust/crates/platform/reference-data/REFERENCE-DATA-DESIGN.md:2026](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/reference-data/REFERENCE-DATA-DESIGN.md#L2026).

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Observability is not validation or disclosure permission. Use established verification interfaces and scoped synthetic tests; never report a skipped check as pass. For scope isolation, require current scoped policy and audience references. Cached presence, package acquisition and successful validation do not grant disclosure or further use.

**File-specific invariant:** Approved dataset scope and current audience qualification are separate from fetched or parsed content; absent matching disclosure evidence withholds the projected values.

# Integration

```text
sanitized dataset event and verified audience policy
   ↓
scope isolation
   ↓
authorized observers and synthetic validation
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible scope isolation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceIncomplete`, `DisclosureDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `evidence_kind`, `scope_ref`, `fixture_revision`, `status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [R07](../../REFERENCE-DATA-ACCEPTANCE-170.md#r07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fixture scope A includes approved toy row; request B lacks matching scope qualification. B receives no row value and current catalogue stays unchanged.

Original acceptance trace: `rust/crates/platform/reference-data/REFERENCE-DATA-ACCEPTANCE-170.md#r07`. This is design qualification only; execution and owner acceptance remain NotRun.
