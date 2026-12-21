# Ownership

This file owns the proposed `activation::mod` Contracts boundary. Implement it at `src/activation/mod.rs` after the corresponding qualified gates are available.

Exact repository placement verified against [pinned master](../../CONTRACTS-DESIGN.md) line 1112 for `rust/crates/domains/contracts/src/activation/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Activate only on exact executed edition, authorized lifecycle revision, valid conditions and effective time. Execution and effective activation are separate durable outcomes.

Reconciliation rule: activation catalogue preserves recorded agreement edition and owner lifecycle status, not signature or authority execution; direct owner interfaces are exactly activation_request.rs, activation_requirements.rs, effective_date.rs, execution_reference.rs, approval_reference.rs, condition_precedent_reference.rs, regulatory_approval_reference.rs, activation_decision.rs, conditional_activation.rs, delayed_activation.rs, activation_evidence.rs, verification.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `activation_decision.rs.md`, `activation_evidence.rs.md`, `activation_request.rs.md`, `activation_requirements.rs.md`, `approval_reference.rs.md`, `condition_precedent_reference.rs.md`, `conditional_activation.rs.md`, `delayed_activation.rs.md`, `effective_date.rs.md`, `execution_reference.rs.md`, `regulatory_approval_reference.rs.md`, `verification.rs.md`.

# Integration

```text
executed edition and independently verified conditions
   ↓
activation::mod
   ↓
Contracts state transition owner
```

Resolve the verified scope, operative reference and relevant revision before advancing state.

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish ConditionsIncomplete / AuthorityUnavailable. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `signed_revision, approved_scope, evidence_cut, effective_at`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

File-specific proposed acceptance (NotRun): Two agreement records share title; one has supplied activation status, other only a draft edition; reader displays both without activating either.

Case trace: [c07](../../CONTRACTS-FOUNDATION-AND-OBLIGATIONS-ACCEPTANCE-117.md#c07).

See [C07](../../CONTRACTS-FOUNDATION-AND-OBLIGATIONS-ACCEPTANCE-117.md#c07). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
