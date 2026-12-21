# Ownership

This file owns the replay protection contract for Reference Data `security`. The planned target `src/security/replay_protection.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 2024.

Exact owning design pin: [rust/crates/platform/reference-data/REFERENCE-DATA-DESIGN.md:2024](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/reference-data/REFERENCE-DATA-DESIGN.md#L2024).

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Observability is not validation or disclosure permission. Use established verification interfaces and scoped synthetic tests; never report a skipped check as pass. For replay protection, pin the original scope and checkpoint. Stage incomplete or incompatible data; restored derived copies do not establish authority, freshness or writer eligibility.

**File-specific invariant:** Repeated observation of a previously recorded dataset release must not duplicate the release or replace separate current-version evidence. Changed edition metadata remains separately unqualified.

# Integration

```text
sanitized dataset event and verified audience policy
   ↓
replay protection
   ↓
authorized observers and synthetic validation
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible replay protection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two synthetic release observations share original release ID and edition E1; one duplicate leaves single release record. A later descriptor with different edition remains separate and unresolved.

Original acceptance trace: `rust/crates/platform/reference-data/REFERENCE-DATA-ACCEPTANCE-170.md#r07`. This is design qualification only; execution and owner acceptance remain NotRun.
