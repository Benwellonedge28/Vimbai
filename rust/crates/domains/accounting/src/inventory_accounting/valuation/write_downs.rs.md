<!-- Write Downs owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the `inventory_accounting/valuation/write_downs` Accounting contract for the inventory adjustment workflow. Planned source: `rust/crates/domains/accounting/src/inventory_accounting/valuation/write_downs.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit. The pinned owner design declares `src/inventory_accounting/valuation/write_downs.rs` at line 1132.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Recognize only approved measured shortfall and retain historic cost with a separate exact linked effect. Group qualification: Measurement update cannot alter physical inventory.

# Integration

~~~text
approved valuation and actual owned quantity
   ↓
Write Downs owner evidence
   ↓
inventory adjustment workflow
~~~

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

**Proposed; NotRun.** Given: Three units received, two accepted and one quarantined, each USD 10. A sales view requests profit before accepted issue cost evidence is available. Expected: Recognize only eligible evidenced amounts/cut; known two accepted units USD 20 cannot be substituted for exact issued cost. Show missing cost explicitly. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.

## As built, 2027-01-02

Built in `inventory_accounting/valuation/write_downs.rs`. Tested by `only_an_approved_shortfall_is_written_down`.
