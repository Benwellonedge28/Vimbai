# Equity and payroll export boundary

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Payroll sums only. The nine subjects this crate had are kept, each in one place: payroll and its journal here, the others where their second copy already
was. The new files the crate's design proposes (`remuneration/`, `equity/`, `retirement/`) are not made: the same design forbids it until their owner is
decided, and pension and share mathematics belong to the Actuarial and Financial Instruments crates that are still to be built.

| Subject | Where it is |
| --- | --- |
| What is taken from pay | [payroll.rs](payroll.rs.md) |
| The journal of a payroll | [payroll_accounting.rs](payroll_accounting.rs.md) |
| Profit sharing, buyout and goodwill of partners | [group_accounting](../../group_accounting/src/lib.rs.md) |
| Pension plans | [pension.rs](../../group_accounting/src/pension.rs.md) |
| Earnings per share | [investor_metrics.rs](../../ratios_statements/src/investor_metrics.rs.md) |
| Partners who join, leave or die; revaluation; winding up | [partnerships](../../../domains/partnerships/src/lib.rs.md) |
| Bonus and rights issues, dividends, share classes, share issues | [equity](../../../domains/equity/src/lib.rs.md) |

Pinned source: [rust/crates/calculations/equity_payroll/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/equity_payroll/src/lib.rs). Git blob `0a02c684ce4dcab181e29eb05336cd47e1f883c5`.

**Observed at the pin.** Root groups equity and payroll modules and compatibility exports.

**Implementation and preservation contract.** Preserve actual exports; comments and queued modules are not proof of a mounted route or counterpart effect.

**Acceptance and floor.** Compile known import fixtures, independently inventory routable endpoints.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/calculations/equity_payroll/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/lib.rs). Start at the pinned review anchor **mod eps**, line 10; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/equity_payroll/src/lib.rs:14` (`pub mod payroll;`): The facade declares payroll calculations alongside partnership and equity modules as separate modules.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Keep payroll calculation request schema and result type distinct from partnership/equity output references even where amount fields share names.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/equity_payroll/src/lib.rs
   ↓
authorized domain or financial reader
```

# Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

# Serialization

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Mock payroll result and partnership result equal amounts but different module IDs; preserve each type and no payroll posting receipt.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0736 · rust/crates/calculations/equity_payroll/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/lib.rs.md)

Source Git blob: 0a02c684ce4dcab181e29eb05336cd47e1f883c5. Companion SHA-256: 2b3e0b2925508d1323e0a7a78b18d4895c8973ddfcfbacce393efceb3423f581.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/Cargo.toml): vimbai_equity_payroll. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod eps, L10](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/lib.rs#L10)
- [mod partnership, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/lib.rs#L11)
- [mod partnership_changes, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/lib.rs#L12)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
