# Ownership

This file owns the commercial term integrity contract for Procurement `security`. The planned target `src/security/commercial_term_integrity.rs` appears in the [pinned master](../../PROCUREMENT-DESIGN.md) at source line 2532.

Exact repository placement verified against [pinned master](../../PROCUREMENT-DESIGN.md) line 2532 for `rust/crates/domains/procurement/src/security/commercial_term_integrity.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Use separate scoped request, review and approval evidence against exact revision. Retain sealed or private record details, including existence metadata, under current authorization. Evidence checks do not imply legal compliance or operating effectiveness. Attach commercial term integrity to the exact named security boundary, keeping claimed, accepted and independently verified status separate.

Reconciliation rule: An ordinary stationery supplier quote-term record retains an external review reference and exact offer edition; a later changed commercial term requires separate review metadata.

# Integration

```text
governed procurement policy and current scoped actor
   ↓
commercial term integrity
   ↓
review and minimum-necessary disclosure
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible commercial term integrity work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionStale`, `DisclosureDenied`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `RoleRef`, `Scope`, `Purpose`, `PolicyRevision`, `RequestRevision`, `ApprovalRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Quote Q@1 reviewed; Q@2 changes delivery fee. Q@2 is unreviewed and Q@1 remains historical.

Case trace: [f](../../PROCUREMENT-ACCEPTANCE-161.md#f).

Apply [F](../../PROCUREMENT-ACCEPTANCE-161.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
