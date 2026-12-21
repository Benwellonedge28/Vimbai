# Ownership

This file owns the proposed `novation::mod` Contracts boundary. Implement it at `src/novation/mod.rs` after the corresponding qualified gates are available.

Exact planned location: [pinned master](../../CONTRACTS-DESIGN.md) line 1599; design only, not implementation or execution evidence.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Expose replacement contract and expressly documented release links. Do not shift unaffected rights or obligations or remove retained responsibility.

Reconciliation rule: Novation proposal and independently confirmed replacement agreement remain distinct linked record editions. Exact direct child contracts: `completion.rs`, `consent_evidence.rs`, `continuing_party_reference.rs`, `incoming_party_reference.rs`, `novation_case.rs`, `original_contract_reference.rs`, `outgoing_party_reference.rs`, `release_reference.rs`, `replacement_contract_reference.rs`, `replacement_obligation_reference.rs`.

# Integration

```text
verified party and authority evidence
   ↓
novation::mod
   ↓
Contracts rights and obligations register
```

Resolve the verified scope, operative reference and relevant revision before advancing state.

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish ConsentMissing / RevisionConflict. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `source_edition, operative_scope, consent_ref, successor_or_agent_ref`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

File-specific proposed acceptance (NotRun): Proposal P points from A to B but acceptance missing; retain A as the existing confirmed record and B as proposed.

See [L04](../../CONTRACTS-DELIVERY-AND-TRANSITIONS-ACCEPTANCE-118.md#l04). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
