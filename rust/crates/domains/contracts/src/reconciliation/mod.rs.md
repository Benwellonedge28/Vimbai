# Ownership

This file owns the proposed `reconciliation::mod` boundary at planned path `src/reconciliation/mod.rs`.

Exact planned location: [pinned master](../../CONTRACTS-DESIGN.md) line 2385; design only, not implementation or execution evidence.

# Does not own

This file does not own database algorithms, identity, global Security policy, contract legal advice, payment transfer, Accounting recognition or Ledger posting; rely on competent source-owner interfaces.

# Invariants

Expose comparisons and owner-directed correction requests rather than mutations. Matching amount or transport status without owner and identity is insufficient.

Reconciliation rule: Record reconciliation reports exact missing and mismatched agreement references rather than relying on counts. Exact direct child contracts: `amendment_reconciliation.rs`, `contract_to_approval.rs`, `contract_to_document.rs`, `contract_to_invoice.rs`, `contract_to_payable.rs`, `contract_to_project.rs`, `contract_to_purchase_order.rs`, `contract_to_receivable.rs`, `contract_to_recognition.rs`, `contract_to_sales_order.rs`, `contract_to_settlement.rs`, `contract_to_signature.rs`, `discrepancy.rs`, `obligation_to_performance.rs`, `performance_to_acceptance.rs`, `reconciliation_case.rs`, `reconciliation_result.rs`, `remediation_request.rs`, `termination_reconciliation.rs`.

# Integration

```text
independently verified source records
   ↓
reconciliation::mod
   ↓
Contracts comparison and owner remediation
```

Resolve the verified scope and exact pinned revision before admitting a query, disclosure or potential effect.

# Scalability

No semantic limit is imposed on eligible contract records. Bound work per attempted request and keep resumable state; backpressure never drops durable operations or changes authority.

# Determinism

Pin authoritative scope, source cut, policy edition and ordering; use enforced committed revision followed by stable qualified ID as needed. Replays preserve intent and outcome rather than inferring from arrival order.

# Resource safety

Use safe Rust. Release resource leases on cancellation and retain stable outcome lookup state. Materialize only approved fields and never hold a persistence transaction across external calls.

# Errors

Expose typed ReferenceMismatch / UnverifiedOutcome dispositions. Definite no-write, unavailable and unknown-effect outcomes need separate handling; do not log private payloads.

# Serialization

Use explicit versioned form with `scope, left_cut, right_cut, discrepancy_ref`. Distinguish missing, withheld, invalid and numeric zero. Reject unknown state-changing semantics before mutation.

# Testing

File-specific proposed acceptance (NotRun): Expected A1 A2, observed A1 A3; record missing A2 and unexpected A3 even though total count equals two.

See [V05](../../CONTRACTS-RUNTIME-AND-CUTOVER-ACCEPTANCE-119.md#v05). **NotRun.** Exercise this invariant with matching input, a closely related stale/missing input, and replay of the original identity. Assert that non-owner state did not change.
