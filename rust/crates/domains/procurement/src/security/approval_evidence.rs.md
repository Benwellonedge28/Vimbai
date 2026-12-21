# Ownership

This file owns the approval evidence contract for Procurement `security`. The planned target `src/security/approval_evidence.rs` appears in the [pinned master](../../PROCUREMENT-DESIGN.md) at source line 2526.

Exact owning design pin: [rust/crates/domains/procurement/PROCUREMENT-DESIGN.md:2526](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/procurement/PROCUREMENT-DESIGN.md#L2526).

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Use separate scoped request, review and approval evidence against exact revision. Retain sealed or private record details, including existence metadata, under current authorization. Evidence checks do not imply legal compliance or operating effectiveness. Keep approval evidence scoped to its issuer, original recorded purpose and revision. Scope or authority cannot be inferred from a label, vendor submission or document existence.

**File-specific invariant:** An independent ordinary stationery procurement approval-review document pointer is exact to price, quantity and requisition edition, not an order or actual approval action.

# Integration

```text
governed procurement policy and current scoped actor
   ↓
approval evidence
   ↓
review and minimum-necessary disclosure
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible approval evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Requisition R@1 reviewed for ten packs; R@2 proposes twelve packs. Reader displays prior reviewed reference and new pending, no order created.

Original acceptance trace: `rust/crates/domains/procurement/PROCUREMENT-ACCEPTANCE-161.md#f`. This is design qualification only; execution and owner acceptance remain NotRun.
