<!-- Accounting acquisition cost; planned design only, no implementation claimed. -->

# Ownership

This file owns the `inventory_accounting/acquisition_cost` Accounting contract for the accounting for inventory and cost of sales. Planned source: `rust/crates/domains/accounting/src/inventory_accounting/acquisition_cost.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no payment, external filing, authority change, or journal execution.

# Invariants

Bind accepted quantity and eligible purchase charges under exact currency/basis; ordered or rejected goods do not qualify. Group qualification: Physical observation, cost assignment and posting remain distinct.

# Integration

~~~text
Inventory and Costing owner facts
   ↓
Accounting acquisition cost
   ↓
accounting for inventory and cost of sales
~~~

# Scalability

No semantic limit is imposed on eligible scoped `inventory_accounting` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry LotId, AcceptedMovement, ExactCost, EffectRef with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC103-04: Given: Three units received, two accepted and one quarantined, each USD 10. A sales view requests profit before accepted issue cost evidence is available. Expected: Recognize only eligible evidenced amounts/cut; known two accepted units USD 20 cannot be substituted for exact issued cost. Show missing cost explicitly. Confirm the acquisition cost outcome keeps the same scoped evidence reference at the declared cut; unrelated effects remain unchanged.

## As built, 2027-01-02

Built in `inventory_accounting/acquisition_cost.rs`. Tested by `only_accepted_units_are_costed`.
