# Ownership

This file owns the `inventory_accounting/valuation/mod` Accounting contract for the inventory adjustment workflow. Planned source: `rust/crates/domains/accounting/src/inventory_accounting/valuation/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact planned placement: [pinned master](../../../ACCOUNTING-DESIGN.md) at source line 1130; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Expose write-down/valuation policy without mutating inventory quantities.

Group qualification: Measurement update cannot alter physical inventory.

Reconciliation rule: Inventory valuation read preserves accepted quantity and independently observed valuation source as separate attributes. Direct child contracts: `net_realisable_value.rs`, `reversals.rs`, `write_downs.rs`.

# Integration

```text
approved valuation and actual owned quantity
   ↓
rust/crates/domains/accounting/src/inventory_accounting/valuation/mod.rs
   ↓
inventory adjustment workflow
```

Logical roles: CostBasis, EstimateEdition, Adjustment, PriorReceipt. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `inventory_accounting/valuation` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry CostBasis, EstimateEdition, Adjustment, PriorReceipt with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

Historical named case `ACC103-04` (NotRun), exact verified owner master line 2107; [owner master](../../../ACCOUNTING-DESIGN.md).

File-specific proposed acceptance (NotRun): Observed office-stock quantity 4 has cost evidence for only 3; report three cost-qualified and one unresolved.

[ACC103-04 acceptance](../../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

## As built, 2027-01-02

Built in `inventory_accounting/valuation.rs`.
