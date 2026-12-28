# Statutory-style corporate model

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Company tax at a rate the caller sends. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| The four parts add up to the tax, to the cent | `the_four_parts_add_up_to_the_tax` |
| The effective rate is after credits | `effective_rate_is_net_of_credits` |
| The simple view needs the rate. Until 2026-12-26 it was 25% when none was sent | `the_simple_view_needs_the_rate` |
| Long amounts keep every digit | `the_simple_view_keeps_every_digit` |

Still open: the simple view uses 25% when no rate is sent. See the readiness register.

Pinned source: [rust/crates/calculations/tax/src/statutory.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/statutory.rs). Git blob `e13f5ab82cd6d16ce6de5c32487cd0af6ac7e82d`.

**Observed at the pin.** Applies caller flat rate to adjusted profit, nets credit and divides liability into four modeled installments; effective rate is net liability over accounting profit.

**Implementation and preservation contract.** Retain gross/net and zero guard. Installment estimate is not approved payment or authoritative policy.

**Acceptance and floor.** Credits reduce output and effective rate; zero profit and excessive deductions fixture separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Batch 115 readiness rider: Do not reuse corporate tax model as withholding policy

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `e13f5ab82cd6d16ce6de5c32487cd0af6ac7e82d`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Tax formula owner and rule registry

**Typed input and preconditions:** Qualified RuleRevision, ReportingCut and exact profit/credits; pinned corporate flat model and effective-rate guard..

**Required result:** Keep model and its context labeled; payroll deductions select independently authorized rules matching purpose.

**Failure/no-effect boundary:** No installment estimates authorize scheduled payment or represent current withholding law.

**Acceptance cases (NotRun):**

- B115-16-A: Zero profit preserves legacy rate-display behavior, separate from evidence status.
- B115-16-B: Payroll policy request must not dispatch to corporate calculator merely because numbers fit.


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/tax/src/statutory.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/statutory.rs). Start at the pinned review anchor **struct TaxAdjustment**, line 18; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob e13f5ab82cd6d16ce6de5c32487cd0af6ac7e82d): Code exposes statutory corporate calculations and combined compute paths.

Proposed qualified behavior: Require current authorized version for relevant effective event as-of, preserving historic calculation basis; unknown explicit rather than fallback.

Revision 48 source observation at 2187ba166dcc (blob e13f5ab82cd6d16ce6de5c32487cd0af6ac7e82d): Separate API applies flat-style taxable-profit computation.

Proposed protected behavior: No current law extrapolation from compatibility numbers. Admit inputs under separately validated rule set and derive no filing status.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/tax/src/statutory.rs:56` (`pub struct CorporateTaxResult {`): Module defines a calculated corporate tax result separately from input and installment types.

Reconciliation rule: A calculated result and an externally observed record must carry different evidence types; no calculation generates acceptance or settlement.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/tax/src/statutory.rs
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

Encode versioned rule, fact and edition identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Give a synthetic calculation result without an authority receipt; display calculated only and keep external acceptance and settlement unknown.

Proposed acceptance IDs TFX01, TFX02 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC01, TC08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0824 · rust/crates/calculations/tax/src/statutory.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/statutory.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/statutory.rs.md)

Source Git blob: e13f5ab82cd6d16ce6de5c32487cd0af6ac7e82d. Companion SHA-256: fa8d3549036bcb427ea6b6326f178cd1d0690b04947f6f591d09244af43b7173.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/Cargo.toml): vimbai_tax. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct TaxAdjustment, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/statutory.rs#L18)
- [struct TaxCredit, L28](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/statutory.rs#L28)
- [struct CorporateTaxInput, L35](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/statutory.rs#L35)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
