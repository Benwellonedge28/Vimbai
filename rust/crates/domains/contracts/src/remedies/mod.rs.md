# Ownership

This file owns the proposed `remedies::mod` Contracts boundary. Implement it at `src/remedies/mod.rs` after the corresponding qualified gates are available.

Exact repository placement verified against [pinned master](../../CONTRACTS-DESIGN.md) line 1728 for `rust/crates/domains/contracts/src/remedies/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Expose recorded remedy eligibility and status without implementing enforcement or finance. Neither an allegation nor a qualified remedy decision substitutes for verified payment or posting.

Reconciliation rule: Remedy catalogue exposes source agreement and supplied external review references as metadata, not enforcement permission or legal action. Exact local direct children: remedy_reference.rs, remedy_request.rs, cure_reference.rs, replacement_reference.rs, compensation_reference.rs, damages_reference.rs, penalty_reference.rs, specific_performance_reference.rs, rescission_reference.rs, enforcement_reference.rs, financial_consequence_reference.rs, reconciliation.rs.

Exact direct planned child contracts: `compensation_reference.rs.md`, `cure_reference.rs.md`, `damages_reference.rs.md`, `enforcement_reference.rs.md`, `financial_consequence_reference.rs.md`, `penalty_reference.rs.md`, `reconciliation.rs.md`, `remedy_reference.rs.md`, `remedy_request.rs.md`, `replacement_reference.rs.md`, `rescission_reference.rs.md`, `specific_performance_reference.rs.md`.

# Integration

```text
qualified assertions, competent review and owner receipts
   ↓
remedies::mod
   ↓
Contracts dispute register and owners’ requests
```

Resolve the verified scope, operative reference and relevant revision before advancing state.

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish ClaimUnresolved / SettlementUnknown. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `case_id, decision_ref, relief_scope, exact_currency, owner_outcome`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

File-specific proposed acceptance (NotRun): Two fictional remedy records share title but have distinct source agreement additions and linked versus absent enforcement reference; reader preserves both without enforcement.

Case trace: [l07](../../CONTRACTS-DELIVERY-AND-TRANSITIONS-ACCEPTANCE-118.md#l07).

See [L07](../../CONTRACTS-DELIVERY-AND-TRANSITIONS-ACCEPTANCE-118.md#l07). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
