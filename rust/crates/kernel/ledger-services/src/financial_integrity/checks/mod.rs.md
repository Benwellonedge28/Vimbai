# Ownership

This file owns the Ledger Services `financial_integrity/checks/mod` contract for authorized integrity reviewer. Its source destination, `rust/crates/kernel/ledger-services/src/financial_integrity/checks/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md:563](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md#L563).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Dispatch selected predicates under a pinned plan; never substitute another check when one cannot run.

Assurance follows mandatory checks and verified coverage, not a legacy ratio.

**File-specific invariant:** Check catalogue preserves selected mandatory check descriptors and supplied result/coverage metadata; import does not execute a check or replace a missing predicate. Exact owning direct interfaces: journal_balance.rs, trial_balance.rs, account_balance.rs, journal_structure.rs, hash_integrity.rs, history_continuity.rs, record_completeness.rs, duplicate_identity.rs, reference_integrity.rs, correction_integrity.rs, currency_integrity.rs, scope_integrity.rs, period_integrity.rs, projection_integrity.rs. Direct owner-local child contracts: `account_balance.rs.md`, `correction_integrity.rs.md`, `currency_integrity.rs.md`, `duplicate_identity.rs.md`, `hash_integrity.rs.md`, `history_continuity.rs.md`, `journal_balance.rs.md`, `journal_structure.rs.md`, `period_integrity.rs.md`, `projection_integrity.rs.md`, `record_completeness.rs.md`, `reference_integrity.rs.md`, `scope_integrity.rs.md`, `trial_balance.rs.md`.

# Integration

```text
pinned check plan and qualified owner records
   ↓
rust/crates/kernel/ledger-services/src/financial_integrity/checks/mod.rs
   ↓
authorized integrity reviewer
```

Logical typed contract: PlanEdition, ScopedCut, RequiredChecks, CheckOutcome, ActualGrade. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped financial integrity work. Checkpoint completed checks at bounded boundaries and stop dependent work when prerequisites are absent. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Checkpoint completed checks at bounded boundaries and stop dependent work when prerequisites are absent. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for EvidenceMissing, ScopeMismatch, PredicateFailed. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with PlanEdition, ScopedCut, RequiredChecks, CheckOutcome, ActualGrade. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

[LS97-01 acceptance](../../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, vary the specific evidence required by this predicate while keeping aggregate counts equal. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Two synthetic check lists same size, one has missing mandatory check outcome pointer. Reader retains incomplete status separately from completed coverage, no execution.

Original acceptance trace: `LS97-01`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-01

Built in `mod.rs`. The ledger kernel's own types are reused rather than made again.
