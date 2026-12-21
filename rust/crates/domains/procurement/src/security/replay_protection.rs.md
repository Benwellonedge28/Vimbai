# Ownership

This file owns the replay protection contract for Procurement `security`. The planned target `src/security/replay_protection.rs` appears in the [pinned master](../../PROCUREMENT-DESIGN.md) at source line 2533.

Exact owning design pin: [rust/crates/domains/procurement/PROCUREMENT-DESIGN.md:2533](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/procurement/PROCUREMENT-DESIGN.md#L2533).

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Use separate scoped request, review and approval evidence against exact revision. Retain sealed or private record details, including existence metadata, under current authorization. Evidence checks do not imply legal compliance or operating effectiveness. Attach replay protection to the exact named security boundary, keeping claimed, accepted and independently verified status separate.

**File-specific invariant:** Read-only ordinary procurement evidence history deduplicates repeated identical original receipt references in reporting, never replays purchase effects.

# Integration

```text
governed procurement policy and current scoped actor
   ↓
replay protection
   ↓
review and minimum-necessary disclosure
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible replay protection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionStale`, `DisclosureDenied`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `RoleRef`, `Scope`, `Purpose`, `PolicyRevision`, `RequestRevision`, `ApprovalRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [F](../../PROCUREMENT-ACCEPTANCE-161.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two imported copies of sourcing receipt E share original reference; independently issued receipt F has similar label but distinct ID. Reader presents E once and F separately, no order effect.

Original acceptance trace: `rust/crates/domains/procurement/PROCUREMENT-ACCEPTANCE-161.md#f`. This is design qualification only; execution and owner acceptance remain NotRun.
