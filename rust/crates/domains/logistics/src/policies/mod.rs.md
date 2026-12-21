# Ownership

This file owns the policies module surface contract for Logistics `policies`. The planned target `src/policies/mod.rs` appears in the [pinned master](../../LOGISTICS-DESIGN.md) at source line 501.

Exact repository placement verified against pinned master line 501; planned design only, not implementation evidence.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Separate anomaly, verified discrepancy, independent contract/insurance decision, return authorization and approved disposition. No live actions, intrusive tracking, hazardous handling instructions, financial claim execution or autonomous escalation. Expose the mapped child interfaces: `approval_policy.rs`, `carrier_selection_policy.rs`, `cold_chain_policy.rs`, `consolidation_policy.rs`, `custody_policy.rs`, `delivery_policy.rs`, `dispatch_policy.rs`, `effective_policy.rs`, `exception_policy.rs`, `handling_policy.rs`, `offline_policy.rs`, `packaging_policy.rs`, `planning_policy.rs`, `retention_policy.rs`, `returns_policy.rs`, `shipment_policy.rs`, `validation.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Reconciliation rule: A shipment policy catalogue is descriptive metadata; policy versions and independent shipment evidence remain separate, and import cannot establish any owner outcome. Exact direct child interfaces: planning_policy.rs, consolidation_policy.rs, shipment_policy.rs, packaging_policy.rs, handling_policy.rs, carrier_selection_policy.rs, dispatch_policy.rs, custody_policy.rs, delivery_policy.rs, returns_policy.rs, cold_chain_policy.rs, exception_policy.rs, approval_policy.rs, offline_policy.rs, retention_policy.rs, effective_policy.rs, validation.rs.

# Integration

```text
qualified discrepancy observations and current case decisions
   ↓
policies module surface
   ↓
supervised exception and return review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible policies module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `DispositionUnverified`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ExceptionId`, `ConsignmentRef`, `OriginalLegId`, `SourceEvidence`, `Quantity`, `ClaimRef`, `DispositionRef`, `ApprovalRef`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Stationery shipment policy A is superseded by B before a received observation; preserve the observation link to A and do not mark dispatch or delivery as completed.

Apply [Q](../../LOGISTICS-ACCEPTANCE-161.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
