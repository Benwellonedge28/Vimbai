# Ownership

This file owns the proposed `remedies::penalty_reference` Contracts boundary. Implement it at `src/remedies/penalty_reference.rs` after the corresponding qualified gates are available.

Exact planned location: [pinned master](../../CONTRACTS-DESIGN.md) line 1735; design only, not implementation or execution evidence.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Link authorized determination and applicable period, with contested status separate. Neither an allegation nor a qualified remedy decision substitutes for verified payment or posting.

Reconciliation rule: Penalty reference descriptor records source clause, edition and amount observation without calculating a charge.

# Integration

```text
qualified assertions, competent review and owner receipts
   ↓
remedies::penalty_reference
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

File-specific proposed acceptance (NotRun): Two references differ in clause edition and have same observed amount; retain both independently.

See [L07](../../CONTRACTS-DELIVERY-AND-TRANSITIONS-ACCEPTANCE-118.md#l07). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
