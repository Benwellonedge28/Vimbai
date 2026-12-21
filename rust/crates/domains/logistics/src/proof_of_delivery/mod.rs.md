# Ownership

This file owns the proof of delivery module surface contract for Logistics `proof_of_delivery`. The planned target `src/proof_of_delivery/mod.rs` appears in the [pinned master](../../LOGISTICS-DESIGN.md) at pinned source line 1601.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Differentiate packed, dispatched, physically arrived, custody accepted, inspected and independently accepted inventory. Count only qualified leg/handling-unit transitions. These are record contracts, not loading, routing or vehicle instructions. Expose the mapped child interfaces: `condition_evidence.rs`, `delivery_evidence.rs`, `document_reference.rs`, `exception_evidence.rs`, `location_evidence.rs`, `partial_acceptance.rs`, `photograph_reference.rs`, `quantity_evidence.rs`, `recipient_confirmation.rs`, `reconciliation.rs`, `signature_reference.rs`, `timestamp_evidence.rs`, `verification.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Separate observed arrival, custody change and explicitly accepted delivery with original package identity.

# Integration

```text
scoped authorized handover and movement observations
   ↓
proof of delivery module surface
   ↓
qualification of custody and Logistics completion
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible proof of delivery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CustodyGap`, `AcceptanceMissing`, `QuantityConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsignmentId`, `LegId`, `UnitRef`, `ExactQuantity`, `Unit`, `FromCustodian`, `ToCustodian`, `ObservedAt`, `AcceptanceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A carrier reports 10 arrived but owner confirms seven package IDs only; give seven accepted, three unresolved, no billing or stock inference.

Original acceptance context: Apply [M](../../LOGISTICS-ACCEPTANCE-161.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
