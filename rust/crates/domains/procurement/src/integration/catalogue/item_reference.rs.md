# Ownership

This file owns the item reference contract for Procurement `integration/catalogue`. The planned target `src/integration/catalogue/item_reference.rs` appears in the [pinned master](../../../PROCUREMENT-DESIGN.md) at source line 2066.


Exact planned placement: [pinned master](../../../PROCUREMENT-DESIGN.md) at source line 2066; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Procurement owns prepared sourcing/award evidence; Purchases owns authorized orders, Inventory stock, Budgeting reservations, Payables obligations, Accounting recognition, Ledger Services posting. A workflow result or message cannot substitute for authoritative outcomes. Keep item reference scoped to its issuer, original recorded purpose and revision. Scope or authority cannot be inferred from a label, vendor submission or document existence.

Reconciliation rule: A catalogue reference preserves the catalogue item ID and revision attached to the original office supplies request; later display-label updates cannot replace the original selection.

# Integration

```text
versioned original owner facts and qualified approved sourcing outcomes
   ↓
item reference
   ↓
separate domain receipts and qualified handoffs
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible item reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnerEvidenceMissing`, `UnqualifiedAuthority`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OwnerRef`, `Scope`, `SourceRevision`, `ApprovalRef`, `ReceiptKind`, `OperationId`, `Amount`, `Currency`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): A paper request references item P1 revision 2 named A4 Paper; rename the catalogue item at revision 3 and verify the request still returns P1 revision 2.

Apply [G](../../../PROCUREMENT-ACCEPTANCE-161.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
