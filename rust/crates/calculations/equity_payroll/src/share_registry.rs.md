# Share class and issue estimates

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Moved on 2026-12-26 to the equity domain, which had the same rules and keeps the records: share classes, issues and buybacks to
[share_classes.rs](../../../domains/equity/src/share_classes.rs.md), and the entry of an issue to
[issued_share_capital.rs](../../../domains/equity/src/issued_share_capital.rs.md).

Pinned source: [rust/crates/calculations/equity_payroll/src/share_registry.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/equity_payroll/src/share_registry.rs). Git blob `3bb255a47a93ff987f530c123a34a3c9ba253135`.

**Observed at the pin.** new_share_class checks voting; issue_shares caps authorized; buyback reduces issued count; capital_summary aggregates; journal helper assumes nominal one.

**Implementation and preservation contract.** Preserve compatibility while labelling assumed nominal; no actual registry update, buyer authorization or securities action.

**Acceptance and floor.** Excess issue, invalid voting right, unavailable buyback quantity and unit nominal fixture.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/equity_payroll/src/share_registry.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/share_registry.rs). Start at the pinned review anchor **struct ShareClassState**, line 5; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/equity_payroll/src/share_registry.rs:30` (`pub struct ClassSummary {`): The module separately defines class summary and capital summary structures.

Revision 53 source observation at 2187ba166dcc (blob 3bb255a47a93ff987f530c123a34a3c9ba253135): Separate share registry calculation module.

Proposed protected behavior: Use scoped class/holder versions and record date; never infer beneficial ownership from display names or units alone.

Revision 34 source observation at 2187ba166dcc (blob 3bb255a47a93ff987f530c123a34a3c9ba253135): The pinned functions operate on supplied registry inputs and can return a journal illustration.

Proposed protected behavior: Protected arithmetic must take an approved stable class revision, exact authorized quantity and holder change basis. It calculates expected totals only; Equity/Ownership validate committed rights, and Accounting checks any posting independently.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Separate class-level summary identity from aggregate amount and typed chronology metadata; same aggregate cannot qualify actual registry mutation.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/equity_payroll/src/share_registry.rs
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

Protected representation: Store exact quantity and currency terms, timing and method. No return body is a registry update.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Two mock class records share label and summary amount; return separate class IDs and preserve aggregate scope without implying an external transaction.

Proposed acceptance IDs GCX01, GCX06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs EQ01, EQ02, EQ07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0744 · rust/crates/calculations/equity_payroll/src/share_registry.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/share_registry.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/share_registry.rs.md)

Source Git blob: 3bb255a47a93ff987f530c123a34a3c9ba253135. Companion SHA-256: 4f684f906712a75e86c24c47a043b51200f918e96208bb85750c5a00e171d473.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/Cargo.toml): vimbai_equity_payroll. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct ShareClassState, L5](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/share_registry.rs#L5)
- [struct ShareIssuanceResult, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/share_registry.rs#L14)
- [struct ShareBuybackResult, L22](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/share_registry.rs#L22)

Local test declarations located: 5; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
