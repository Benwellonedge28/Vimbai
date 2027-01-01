# Ownership

This file owns verification interface composition within Ledger Services’ verification boundary. Planned source: `rust/crates/kernel/ledger-services/src/verification/mod.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin.

Exact owning design pin: [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md:904](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md#L904).

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Expose orchestration only; Core owns financial predicates, adapters evidence readback and the caller publication decisions.

Cross-module requirement: gate grade on mandatory covered checks, not an optional success or response code.

**File-specific invariant:** Verification facade exposes typed supplied verification plan and result references with explicit mandatory-check coverage; no verification, signature or financial operation by import. Exact owning direct interfaces: request.rs, result.rs, verification_plan.rs, assurance_level.rs, evidence_reader.rs, coverage.rs, limitations.rs, journal_verification.rs, transaction_verification.rs, account_verification.rs, balance_verification.rs, reversal_verification.rs, history_verification.rs, checkpoint_verification.rs, proof_verification.rs, reconciliation_verification.rs, snapshot_verification.rs, portable_verification.rs, report.rs. Direct owner-local child contracts: `account_verification.rs.md`, `assurance_level.rs.md`, `balance_verification.rs.md`, `checkpoint_verification.rs.md`, `coverage.rs.md`, `evidence_reader.rs.md`, `history_verification.rs.md`, `journal_verification.rs.md`, `limitations.rs.md`, `portable_verification.rs.md`, `proof_verification.rs.md`, `reconciliation_verification.rs.md`, `report.rs.md`, `request.rs.md`, `result.rs.md`, `reversal_verification.rs.md`, `snapshot_verification.rs.md`, `transaction_verification.rs.md`, `verification_plan.rs.md`.

# Integration

```text
plan-bound evidence from owner readers and Core predicates
   ↓
rust/crates/kernel/ledger-services/src/verification/mod.rs
   ↓
authorized assurance consumer
```

Carry typed context and output provenance through existing owner ports: VerificationPlan, CheckOutcome, Coverage, AssuranceGrade, Limitation. These names describe logical roles, not available Rust symbols.

# Scalability

No semantic limit is imposed on eligible scoped verification records by this module. Use scoped pagination with explicit budgets and continuation; report partial work when exhausted instead of altering results.

# Determinism

Replay under the same authorized selection, immutable input editions and policy revision must yield the same qualification and identifiers. Use stable scoped keys and ordered outputs; no wall-clock defaults or implicit tie-breaking.

# Resource safety

Use Safe Rust; schedule bounded independent checks; cancel dependent work without fabricating results. Do not hold write locks across owner calls. Clear transient work on cancellation and do not commit a success status for incomplete work.

# Errors

Use typed outcomes for MissingPrerequisite, VerificationMismatch, Indeterminate. Preserve retry against the original operation/cursor where valid; distinguish denial from absent evidence without leaking restricted identity.

# Serialization

Carry schema version and scoped stable IDs with VerificationPlan, CheckOutcome, Coverage, AssuranceGrade, Limitation. Encode exact Money via Common with currency and basis; distinguish absent, observed zero and withheld. Unknown grades cannot become qualified on decode.

# Testing

LS95-08 (NotRun), in the owning [Ledger Services design](../../LEDGER-SERVICES-DESIGN.md). Exercise a qualifying result and then alter the exact input implicated by this rule. Assert the grade, evidence reference and preserved prior edition rather than only checking success.

**File-specific proposed acceptance (NotRun):** Two mock verification records share success label but one missing mandatory coverage pointer; status remains incomplete and no actual proof or credential processed.

Original acceptance trace: `LS95-08`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-01

Built in `mod.rs`. The ledger kernel's own types are reused rather than made again.
