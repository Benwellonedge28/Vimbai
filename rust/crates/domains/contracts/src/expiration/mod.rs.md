# Ownership

This file owns the proposed `expiration::mod` Contracts boundary. Implement it at `src/expiration/mod.rs` after the corresponding qualified gates are available.


Exact planned placement: [pinned master](../../CONTRACTS-DESIGN.md) at source line 1785; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Expose expiry assessment without treating it as settlement, deletion or discharge. Close only the affected scope and keep explicitly surviving obligations open.

Reconciliation rule: Expiry metadata stores a declared expiry date and edition independently of surviving open-item references. Explicit child contracts: `expiration_confirmation.rs`, `expiry_assessment.rs`, `expiry_reference.rs`, `notice_reference.rs`, `outstanding_obligation_reference.rs`, `renewal_option_reference.rs`, `surviving_requirement_reference.rs`.

# Integration

```text
qualified termination, expiry or release outcomes
   ↓
expiration::mod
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

File-specific acceptance (NotRun): Store synthetic expiry date day 4 for A with surviving reference W1; after day 4 archived A retains W1 and expiry date.

See [L08](../../CONTRACTS-DELIVERY-AND-TRANSITIONS-ACCEPTANCE-118.md#l08). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
