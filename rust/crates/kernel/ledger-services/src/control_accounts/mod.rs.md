# Ownership

This file owns control accounts interface composition within Ledger Services’ control accounts boundary. Planned source: `rust/crates/kernel/ledger-services/src/control_accounts/mod.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin.

Exact owning design pin: [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md:463](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md#L463).

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Expose relationship and reconciliation entry points; keep error maintenance and report publishing as distinct interfaces.

Cross-module requirement: use cut-qualified membership and per-currency variance; a zero difference does not resolve a break.

**File-specific invariant:** Control accounts catalogue preserves registered account, discrepancy, review and reconciliation-cut references independently; zero variance is not proof of population match or accepted settlement. Exact owning direct interfaces: reference.rs, descriptor.rs, relationship.rs, relationship_version.rs, relationship_reader.rs, control_balance.rs, subsidiary_balance.rs, expected_balance.rs, actual_balance.rs, variance.rs, reconciliation_policy.rs, reconciliation_result.rs, classifications/mod.rs, errors/mod.rs, reports/mod.rs, verification/mod.rs. Direct owner-local child contracts: `actual_balance.rs.md`, `control_balance.rs.md`, `descriptor.rs.md`, `expected_balance.rs.md`, `reconciliation_policy.rs.md`, `reconciliation_result.rs.md`, `reference.rs.md`, `relationship.rs.md`, `relationship_reader.rs.md`, `relationship_version.rs.md`, `subsidiary_balance.rs.md`, `variance.rs.md`.

# Integration

```text
Accounting-approved member mappings and Core balance evidence
   ↓
rust/crates/kernel/ledger-services/src/control_accounts/mod.rs
   ↓
authorized control reconciler
```

Carry typed context and output provenance through existing owner ports: ScopedRelationship, ControlCut, SubsidiaryCut, ExactVariance, Coverage. These names describe logical roles, not available Rust symbols.

# Scalability

No semantic limit is imposed on eligible scoped control accounts records by this module. Use scoped pagination with explicit budgets and continuation; report partial work when exhausted instead of altering results.

# Determinism

Replay under the same authorized selection, immutable input editions and policy revision must yield the same qualification and identifiers. Use stable scoped keys and ordered outputs; no wall-clock defaults or implicit tie-breaking.

# Resource safety

Use Safe Rust; partition member and discrepancy reads by cut and currency. Do not hold write locks across owner calls. Clear transient work on cancellation and do not commit a success status for incomplete work.

# Errors

Use typed outcomes for IncomparableCut, UnverifiedMembership, OpenDiscrepancy. Preserve retry against the original operation/cursor where valid; distinguish denial from absent evidence without leaking restricted identity.

# Serialization

Carry schema version and scoped stable IDs with ScopedRelationship, ControlCut, SubsidiaryCut, ExactVariance, Coverage. Encode exact Money via Common with currency and basis; distinguish absent, observed zero and withheld. Unknown grades cannot become qualified on decode.

# Testing

LS95-01 (NotRun), in the owning [Ledger Services design](../../LEDGER-SERVICES-DESIGN.md). Exercise a qualifying result and then alter the exact input implicated by this rule. Assert the grade, evidence reference and preserved prior edition rather than only checking success.

**File-specific proposed acceptance (NotRun):** Two mock control views report zero difference, one missing expected member reference. Reader distinguishes membership-incomplete from supplied coverage and no closure or posting.

Original acceptance trace: `LS95-01`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-01

Built in `mod.rs`. The ledger kernel's own types are reused rather than made again.
