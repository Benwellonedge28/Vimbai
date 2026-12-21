# Ownership

This file owns the archive traversal verification fixture for Reference Data `tests/security`. The planned target `tests/security/archive_traversal.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 2327.

Exact owning design pin: [rust/crates/platform/reference-data/REFERENCE-DATA-DESIGN.md:2327](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/reference-data/REFERENCE-DATA-DESIGN.md#L2327).

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Observability is not validation or disclosure permission. Use established verification interfaces and scoped synthetic tests; never report a skipped check as pass. Use isolated synthetic archive traversal fixtures and verify exact scoped outcomes plus absence of unauthorized writes; skipped checks are NotRun.

**File-specific invariant:** Archive boundary fixture tests refusal of an entry explicitly marked outside the approved archive scope by the trusted reader; no filesystem paths or traversal payloads are executed.

# Integration

```text
sanitized dataset event and verified audience policy
   ↓
archive traversal
   ↓
authorized observers and synthetic validation
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible archive traversal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Mock inventory reader returns an entry result OutsideApprovedScope. Assert package staged, no dataset published, approved sandbox artifacts unchanged.

Original acceptance trace: `rust/crates/platform/reference-data/REFERENCE-DATA-ACCEPTANCE-170.md#r07`. This is design qualification only; execution and owner acceptance remain NotRun.
