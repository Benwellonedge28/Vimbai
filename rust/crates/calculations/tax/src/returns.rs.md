# Tax return compatibility figures

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The figures for a tax return. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| Differences that stay are added to the profit, and credits come off the tax | `taxable_income_and_payable` |
| The rate has to be sent. Until 2026-12-26 it was 25% for every country | `a_return_needs_the_rate_and_uses_it` |
| Credits cannot make the tax negative | `credits_cannot_push_below_zero` |

Still open: the rate is 25% for every country. See the readiness register.

Pinned source: [rust/crates/calculations/tax/src/returns.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/returns.rs). Git blob `13723bcdecf4e7f743169a19dbb7055002766b64`.

**Observed at the pin.** prepare_tax_return adjusts profit by permanent differences, separately models deferred items and uses fixed .25 rate; credits floor net at zero.

**Implementation and preservation contract.** Preserve categorized outputs, never label as current tax rate, signed return or filing.

**Acceptance and floor.** Profit100 and none adjusted gross25; credit30 gives zero modeled net; zero profit guard.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Batch 115 readiness rider: Mark tax preparation as unfiled

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `13723bcdecf4e7f743169a19dbb7055002766b64`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations prepares under typed policy; external reporting separately authorized

**Typed input and preconditions:** Synthetic policy and exact basis/cut; pinned flat adjustment/credit arithmetic..

**Required result:** Return Prepared/NotFiled separately from authorization/submission, preserving pinned preview under explicit version.

**Failure/no-effect boundary:** Output never files, sends or proves actual law.

**Acceptance cases (NotRun):**

- B115-17-A: Pinned legacy model reproducible without creating a filing record.
- B115-17-B: Missing appropriate production policy yields blocked qualification and no external outcome.


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/tax/src/returns.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/returns.rs). Start at the pinned review anchor **fn py_round4**, line 8; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob 13723bcdecf4e7f743169a19dbb7055002766b64): Produces TaxReturnResult for a typed request.

Proposed qualified behavior: Compute only on qualified data and disclose partial coverage; same total for changed scope/time is not the same edition.

Revision 48 source observation at 2187ba166dcc (blob 13723bcdecf4e7f743169a19dbb7055002766b64): Compatibility return uses a fixed 25 percent corporate rate.

Proposed protected behavior: Qualified path requires approved tax rule and auditable adjustments; missing coverage prevents verified return.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/tax/src/returns.rs:21` (`pub struct TaxReturnRequest {`): Request keeps permanent differences, temporary differences and credits as distinct collections.

Reconciliation rule: A return preparation snapshot retains the edition of each input collection; revisions cannot silently change a prior draft or assert it was filed.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/tax/src/returns.rs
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

File-specific proposed acceptance (NotRun): Prepare synthetic draft D1 from input edition A, then edition B; D1 remains readable against A and B generates a distinct draft.

Proposed acceptance IDs TFX04, TFX09, TFX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC01, TC09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0821 · rust/crates/calculations/tax/src/returns.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/returns.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/returns.rs.md)

Source Git blob: 13723bcdecf4e7f743169a19dbb7055002766b64. Companion SHA-256: f5dd8c5707b1be439555253c29b011faf0df8a67eb642c9f4db82c2fdb8b3041.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/Cargo.toml): vimbai_tax. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn py_round4, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/returns.rs#L8)
- [struct TaxComponent, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/returns.rs#L13)
- [struct TaxReturnRequest, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/returns.rs#L21)

Local test declarations located: 3; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
