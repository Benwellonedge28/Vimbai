# Ownership

This file owns the proposed `rights::mod` Contracts boundary. Implement it at `src/rights/mod.rs` after the corresponding qualified gates are available.

Exact repository placement verified against [pinned master](../../CONTRACTS-DESIGN.md) line 1137 for `rust/crates/domains/contracts/src/rights/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Expose recorded rights and exercise history without promising legal enforceability. Record exercise and disposition without authorizing unrelated rights or payouts.

Reconciliation rule: Rights catalogue preserves referenced agreement clause and supplied requirement descriptors separately, no execution of rights or legal opinion. Exact local direct children: right_reference.rs, right_holder_reference.rs, entitlement_status.rs, exercise_request.rs, exercise_requirements.rs, exercise_evidence.rs, conditional_right.rs, exclusive_right_reference.rs, nonexclusive_right_reference.rs, waiver_reference.rs, transfer_reference.rs, expiry_reference.rs, reconciliation.rs.

Exact direct planned child contracts: `conditional_right.rs.md`, `entitlement_status.rs.md`, `exclusive_right_reference.rs.md`, `exercise_evidence.rs.md`, `exercise_request.rs.md`, `exercise_requirements.rs.md`, `expiry_reference.rs.md`, `nonexclusive_right_reference.rs.md`, `reconciliation.rs.md`, `right_holder_reference.rs.md`, `right_reference.rs.md`, `transfer_reference.rs.md`, `waiver_reference.rs.md`.

# Integration

```text
governing terms and qualified holder evidence
   ↓
rights::mod
   ↓
Contracts rights assessment
```

Resolve the verified scope, operative reference and relevant revision before advancing state.

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish RightUnavailable / Unauthorized. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `right_id, holder_ref, effective_interval, condition_ref`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

File-specific proposed acceptance (NotRun): Two mock rights have same title but different clause IDs; reader preserves separate requirement states without changing contract.

Case trace: [c08](../../CONTRACTS-FOUNDATION-AND-OBLIGATIONS-ACCEPTANCE-117.md#c08).

See [C08](../../CONTRACTS-FOUNDATION-AND-OBLIGATIONS-ACCEPTANCE-117.md#c08). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
