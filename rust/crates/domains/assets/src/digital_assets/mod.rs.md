# Ownership

This file owns the digital assets module surface contract for Assets `digital_assets`. The planned target `src/digital_assets/mod.rs` appears in the [pinned master](../../ASSETS-DESIGN.md) at source line 579.

# Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting.

# Invariants

Class, physical custody, economic ownership and recording scope are distinct. Use stable IDs and sourced classification; a reference or possession alone does not establish title. Expose the mapped local interfaces: `classification.rs`, `digital_property.rs`, `measurement_policy.rs`, `ownership_evidence.rs`, `qualifying_tokens.rs`. Importing the module commits nothing and changes no authority.

The planned facade exposes classification, digital property, qualifying token, ownership evidence and measurement policy records independently without interpreting technical possession or a valuation quote as proof of ownership.

# Integration

```text
authorized asset purchase or ownership evidence
   ↓
digital assets module surface
   ↓
asset register and measurement intake
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible digital assets module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnershipUnverified`, `ClassUnsupported`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_id`, `component_id`, `ownership_ref`, `class_edition`, `use_start`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two digital records share a display label, and only one carries an owner-confirmed title record; the facade returns two separate asset references and marks the other ownership unresolved, with no acquisition or transfer.

Apply [A01](../../ASSETS-ACCEPTANCE-171.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
