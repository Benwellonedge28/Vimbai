# Partnership allocations and goodwill

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Moved on 2026-12-26 to where the same sums already were, in exact decimals: sharing a profit to
[group_accounting/src/partnership.rs](../../group_accounting/src/partnership.rs.md), and buyout and goodwill to
[group_accounting/src/buyout.rs](../../group_accounting/src/buyout.rs.md). Goodwill for part of a year, which only this file could do, went with them.

Pinned source: [rust/crates/calculations/equity_payroll/src/partnership.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/equity_payroll/src/partnership.rs). Git blob `dc559c9cb2edcde097a255ebd9caef322c4e2dd2`.

**Observed at the pin.** partner_buyout compares payable/payment and allocates adjustments by remaining shares; goodwill uses super-profit times years; allocate_profit deducts salary/interest then floors residual.

**Implementation and preservation contract.** Keep signs and zero-share behavior. No ownership changes or financial effects.

**Acceptance and floor.** All-zero shares branch, loss residual zero and profit below benchmark.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/equity_payroll/src/partnership.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/partnership.rs). Start at the pinned review anchor **struct RemainingPartner**, line 7; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/equity_payroll/src/partnership.rs:7` (`pub struct RemainingPartner {`): The module defines typed input records for remaining partners, independently from generated calculation outputs.

Revision 53 source observation at 2187ba166dcc (blob dc559c9cb2edcde097a255ebd9caef322c4e2dd2): Crate exports a pure partnership route separate from domain agreement register.

Proposed protected behavior: Freeze partner/period rule and reject unclear or unauthorised shares before producing qualified result.

Revision 35 source observation at 2187ba166dcc (blob dc559c9cb2edcde097a255ebd9caef322c4e2dd2): The pinned calculator exposes partner_buyout, partnership_goodwill and allocate_profit, distinct from recorded payments.

Proposed protected behavior: Qualify only with approved complete partner ratios and exact currency terms at an effective cut. Reconcile total allocable amount and deterministic rounding. A calculated capital claim is not approved debt, received cash, or accepted ownership transfer.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Retain partner reference identity and input edition separately from equal ownership percentages and calculated amounts; no record may be remapped by label.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/equity_payroll/src/partnership.rs
   ↓
authorized domain or financial reader
```

# Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

# Serialization

Separate holder/control scope, precise decimal amount with currency, ownership revision, source cut and typed owner receipt.

Protected representation: Persist ratio/valuation evidence, exact allocated amounts and scenario classification; no protected financial effect from arithmetic output.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Given two mock remaining partners with same displayed share and different reference IDs, calculation provenance preserves both independently, with no actual register or financial effect.

Proposed acceptance IDs GCX07, GCX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs PT01, PT02, PT06, PT09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0737 · rust/crates/calculations/equity_payroll/src/partnership.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/partnership.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/partnership.rs.md)

Source Git blob: dc559c9cb2edcde097a255ebd9caef322c4e2dd2. Companion SHA-256: 1180796bb83f40d6908f81cf4035b2c02111b9c7f7c1e9296f32b3dc132f892d.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/Cargo.toml): vimbai_equity_payroll. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct RemainingPartner, L7](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/partnership.rs#L7)
- [struct BuyoutRequest, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/partnership.rs#L14)
- [struct CapitalAdjustment, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/partnership.rs#L27)

Local test declarations located: 7; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
