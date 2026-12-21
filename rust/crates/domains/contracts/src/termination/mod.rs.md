# Ownership

This file owns the proposed `termination::mod` Contracts boundary. Implement it at `src/termination/mod.rs` after the corresponding qualified gates are available.


Exact planned placement: [pinned master](../../CONTRACTS-DESIGN.md) at source line 1753; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Expose controlled termination and retention without automatic sunset of surviving obligations. Close only the affected scope and keep explicitly surviving obligations open.

Reconciliation rule: The termination dossier retains requested effective-date metadata and surviving-item references, independent of other closure records. Explicit child contracts: `approval_reference.rs`, `asset_return_reference.rs`, `completion.rs`, `conditional_termination.rs`, `financial_adjustment_reference.rs`, `mutual_termination.rs`, `notice_requirement.rs`, `outstanding_obligation_reference.rs`, `partial_termination.rs`, `settlement_calculation_reference.rs`, `surviving_clause_reference.rs`, `termination_basis_reference.rs`, `termination_case.rs`, `termination_effective_date.rs`, `termination_evidence.rs`, `termination_for_cause.rs`, `termination_for_convenience.rs`, `termination_notice.rs`, `termination_request.rs`.

# Integration

```text
qualified termination, expiry or release outcomes
   ↓
termination::mod
   ↓
Contracts lifecycle and retained obligation readers
```

Resolve the verified scope, operative reference and relevant revision before advancing state.

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish TerminationIncomplete / DischargeUnverified. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `operative_revision, action_ref, effective_time, outstanding_ids, receipt_ref`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

File-specific acceptance (NotRun): Stage synthetic T1 for segment A effective day 5 with surviving warranty W1; day 4 view retains A and W1 while T1 remains future-dated.

See [L08](../../CONTRACTS-DELIVERY-AND-TRANSITIONS-ACCEPTANCE-118.md#l08). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
