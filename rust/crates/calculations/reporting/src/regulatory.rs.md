# Regulatory forms heuristic

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What a bank files with its supervisor. Address `regulatory-report-generate`.

| Rule | Where it is tested |
| --- | --- |
| A filing has a reference, and thirty days from `prepared_on`, which is today when it was not sent | `a_filing_has_a_reference_and_thirty_days` |
| A limit that is not kept stops the filing; the adequacy of the capital is checked too | `a_limit_that_is_not_kept_stops_the_filing` |
| A limit without its figure is not kept. A large exposure that was not sent passed before | `a_limit_without_its_figure_is_not_kept` |
| Three filings are checked only for having figures, and an unknown one is refused | `three_filings_are_checked_for_having_figures` |

Open, for the owner: what those three filings have to be checked for.

Pinned source: [rust/crates/calculations/reporting/src/regulatory.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reporting/src/regulatory.rs). Git blob `a2a520ad78a7f7a1220e0000ee7b48300a5a2fff`.

**Observed at the pin.** generate_report builds filing reference and ValidationCheck outputs; several report types only evaluate completeness, not substantive thresholds.

**Implementation and preservation contract.** Preserve actual response shape and recognize no regulated filing, legal advice, or compliance qualification. Any future validation rules require distinct version and current authoritative basis.

**Acceptance and floor.** Missing required data fails selection; completeness-only FX or capital fixture distinguished from actual regulatory determination and submission.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Batch 104 readiness rider: Do not certify filing from local validation

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `a2a520ad78a7f7a1220e0000ee7b48300a5a2fff`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations produces diagnostics only; Regulatory policy owner supplies applicable version; external recipient alone evidences acceptance.

**Typed input and preconditions:** Jurisdiction and regime identifiers, period, RulesetRevision, exact qualified fields, candidate package digest and optional independent receipt.

**Required result:** Return scoped diagnostic outcomes per input and rule. Distinguish Prepared, LocallyValidated and Acknowledged; only link an acknowledgment that matches package identity.

**Failure/no-effect boundary:** Hardcoded legacy thresholds and generated REG reference are not actual current law, current approval, submission or acknowledgment.

**Acceptance cases (NotRun):**

- B104-05-A: A summary generated with nonempty data but no required validation rule pack is NotEvaluated rather than certified.
- B104-05-B: A receipt for digest A never changes the outcome for candidate digest B.


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/reporting/src/regulatory.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/src/regulatory.rs). Start at the pinned review anchor **struct ReportRequest**, line 12; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 54 source observation at 2187ba166dcc (blob a2a520ad78a7f7a1220e0000ee7b48300a5a2fff): The code describes the legacy readiness gate as completeness alone and returns ready_for_submission.

Proposed protected behavior: Distinguish shape check, rule validation, publication approval, transmitted and accepted; only official acknowledgment for the exact edition advances acceptance.

Revision 48 source observation at 2187ba166dcc (blob a2a520ad78a7f7a1220e0000ee7b48300a5a2fff): Some report types rely on data completeness alone.

Proposed protected behavior: Use versioned selected semantic validation and qualification status; no regulatory applicability inferred from complete fields.

Revision 42 source observation at 2187ba166dcc (blob a2a520ad78a7f7a1220e0000ee7b48300a5a2fff): Some return types pass on field completeness alone.

Proposed protected behavior: Require approved taxonomy/rules and actual coverage; completeness and accepted submission are separate outcomes. No current legal attestation.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Separate input, artifact, approval, publication and delivery. Require comparable owner cuts and currency.

Observed pinned source (line 113, `let count = req.data.len();`): The source measures data completeness using the map count, then uses validation outcomes for its report status string.

Reconciliation rule: A proposed structured readiness projection must record which required fields have actual validation evidence and which are absent; map nonemptiness and generated identifiers alone do not represent external filing evidence.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/reporting/src/regulatory.rs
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

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Use a fictitious report schema containing required item R1 and a data map containing only unrelated item U1; expected result distinguishes nonempty map from missing R1, with no external filing receipt.

Proposed acceptance IDs ASX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC10, TC11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs AR14, AR16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0812 · rust/crates/calculations/reporting/src/regulatory.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/src/regulatory.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/src/regulatory.rs.md)

Source Git blob: a2a520ad78a7f7a1220e0000ee7b48300a5a2fff. Companion SHA-256: b6b90ed23c6ad8f3e679f3256656b35ab70b1cf465bb4f19a581d33e2384c018.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/Cargo.toml): vimbai_reporting. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct ReportRequest, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/src/regulatory.rs#L12)
- [fn jurisdiction, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/src/regulatory.rs#L26)
- [fn figure, L31](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/src/regulatory.rs#L31)

Local test declarations located: 6; not executed by this card.

### Implementation boundary

**Preserve:** Separate input, artifact, approval, publication and delivery. Require comparable owner cuts and currency.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Compare exact source cut and independent owner evidence; missing coverage is explicit. Verify stored artifact and current disclosure separately from generation or job signals.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
