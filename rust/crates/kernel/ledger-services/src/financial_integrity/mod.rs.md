# Ownership

This file owns the Ledger Services `financial_integrity/mod` contract for authorized integrity reviewer. Its source destination, `rust/crates/kernel/ledger-services/src/financial_integrity/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md:551](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md#L551).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose qualified integrity orchestration and keep legacy count/rate reports behind a distinct compatibility boundary.

Assurance follows mandatory checks and verified coverage, not a legacy ratio.

**File-specific invariant:** Integrity facade exposes distinct plan, checks, progress, result and legacy ratio metadata; catalogue reads do not execute checks or certify financial completeness. Exact owning direct interfaces: request.rs, context.rs, result.rs, engine.rs, check_reference.rs, check_catalogue.rs, check_scope.rs, check_status.rs, evidence.rs, assurance.rs, completeness.rs, checks/mod.rs, execution/mod.rs, findings/mod.rs, reports/mod.rs. Direct owner-local child contracts: `assurance.rs.md`, `check_catalogue.rs.md`, `check_reference.rs.md`, `check_scope.rs.md`, `check_status.rs.md`, `completeness.rs.md`, `context.rs.md`, `engine.rs.md`, `evidence.rs.md`, `request.rs.md`, `result.rs.md`.

# Integration

```text
pinned check plan and qualified owner records
   ↓
rust/crates/kernel/ledger-services/src/financial_integrity/mod.rs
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

[LS97-01 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, vary the specific evidence required by this predicate while keeping aggregate counts equal. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Two synthetic integrity reports show same legacy percentage, one has missing mandatory-check reference; reader keeps percentage and qualified coverage separately, no source access or effects.

Original acceptance trace: `LS97-01`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-01

Built in `mod.rs`. The ledger kernel's own types are reused rather than made again.
