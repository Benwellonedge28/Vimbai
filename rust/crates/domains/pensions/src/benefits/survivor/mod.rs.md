# Ownership

This file owns the benefits / survivor module surface contract for Pensions `benefits/survivor`. The planned target `src/benefits/survivor/mod.rs` appears in the [pinned master](../../../PENSIONS-DESIGN.md) at source line 886.

Exact owning design pin: [rust/crates/domains/pensions/PENSIONS-DESIGN.md:886](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/pensions/PENSIONS-DESIGN.md#L886).

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

A projection or eligibility decision cannot disburse; transfer-out and destination acceptance are distinct and tied to the same scoped operation. Expose only mapped local interfaces: `death_benefit.rs`, `dependant_benefit.rs`, `guaranteed_period.rs`, `orphan_benefit.rs`, `spouse_benefit.rs`. Importing the module does not advance a business state.

**File-specific invariant:** Survivor benefits catalogue exposes plan edition, opaque benefit category and review/evidence metadata only, without adjudication, beneficiary identities or disbursement. Exact direct interfaces: spouse_benefit.rs, dependant_benefit.rs, orphan_benefit.rs, death_benefit.rs, guaranteed_period.rs. Direct owner-local child contracts: `death_benefit.rs.md`, `dependant_benefit.rs.md`, `guaranteed_period.rs.md`, `orphan_benefit.rs.md`, `spouse_benefit.rs.md`.

# Integration

```text
approved rule edition and member evidence
   ↓
benefits / survivor module surface
   ↓
benefit review and authorized settlement observer
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible benefits / survivor module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EntitlementUnqualified`, `TransferUnconfirmed`, `DecisionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `entitlement_revision`, `decision_ref`, `member_ref`, `benefit_form`, `transfer_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [P03](../../../PENSIONS-ACCEPTANCE-164.md#p03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two hypothetical survivor benefit descriptors share category, one missing event evidence pointer and one with supplied review pointer; reader preserves separate source IDs and no award or payout.

Original acceptance trace: `rust/crates/domains/pensions/PENSIONS-ACCEPTANCE-164.md#p03`. This is design qualification only; execution and owner acceptance remain NotRun.
