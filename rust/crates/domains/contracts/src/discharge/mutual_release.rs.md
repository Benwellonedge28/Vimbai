# Ownership

This file owns the proposed `discharge::mutual_release` Contracts boundary. Implement it at `src/discharge/mutual_release.rs` after the corresponding qualified gates are available.


Exact planned placement: [pinned master](../../CONTRACTS-DESIGN.md) at source line 1802; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Bind affected parties and terms to precise accepted release and residual obligations. Close only the affected scope and keep explicitly surviving obligations open.

Reconciliation rule: A release reference stores the opaque externally supplied document identifier and named scope without interpreting its validity.

# Integration

```text
qualified termination, expiry or release outcomes
   ↓
discharge::mutual_release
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

File-specific acceptance (NotRun): Attach release artifact X to fictional segment A and inspect segment B; B contains no X and surviving-item references remain separately recorded.

See [L08](../../CONTRACTS-DELIVERY-AND-TRANSITIONS-ACCEPTANCE-118.md#l08). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
