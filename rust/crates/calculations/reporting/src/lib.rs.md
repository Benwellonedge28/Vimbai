# Report calculation facade

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The parts of this crate. Every part works in exact decimals; amounts are answered as text. Names are used through their own file, such as
`reporting::esg`. Every report has an address under `/calc/`, named in the page of its file.

Pinned source: [rust/crates/calculations/reporting/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reporting/src/lib.rs). Git blob `d44c243e2b413fed5e0630036d0ed3589c77b0e3`.

**Observed at the pin.** Exports nine modules; JSON helpers delegate document generation, project calculations, ESG and XBRL to respective modules.

**Implementation and preservation contract.** Preserve existing exports and passthrough shapes. No scheduled run, submission, paid result, or transport delivery is created by wrapper.

**Acceptance and floor.** Compare wrapper outputs and errors to same direct inputs, including unknown document type; check zero persistence.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Batch 104 readiness rider: Do not promote computation evidence into publication

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d44c243e2b413fed5e0630036d0ed3589c77b0e3`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns versioned pure wrappers; Reporting owns artifact lifecycle.

**Typed input and preconditions:** Supported MethodId and version, CanonicalPayload, scoped source revision set and configured budget.

**Required result:** Preserve JSON adapter shape and add qualified computation evidence that binds output to inputs. Consume it as one dependency, not final approval, delivery, or submission.

**Failure/no-effect boundary:** Unsupported method returns a typed failure without publication record. Reuse computations only when immutable dependencies match.

**Acceptance cases (NotRun):**

- B104-30-A: Checklist and calculation successes with no artifact receipt leave report unpublished.
- B104-30-B: Changing one input revision invalidates cached computation evidence even when the rounded output is identical.


# Ownership

This file owns declared module wiring and exports in [`rust/crates/calculations/reporting/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/src/lib.rs). Start at the pinned review anchor **mod analysis**, line 6; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 54 source observation at 2187ba166dcc (blob d44c243e2b413fed5e0630036d0ed3589c77b0e3): The crate exposes ESG and XBRL separately as JSON calculation entry points.

Proposed protected behavior: Version result kinds and source semantics at the boundary instead of routing calculations as published assets.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Separate input, artifact, approval, publication and delivery. Require comparable owner cuts and currency.

Observed pinned source (line 45, `documents::generate_batch(payload)`): The public batch generation adapter delegates directly to the calculations documents module, returning a Result value.

Reconciliation rule: A report batch result describes generation output only; maintain distinct input-item references and prevent that result from asserting scheduled delivery or durable storage.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/reporting/src/lib.rs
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

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Supply a synthetic batch with two distinct request IDs sharing a title; expect separate generation results with those IDs and no delivered or stored status inferred from successful calculation.

Proposed acceptance IDs ASX10, ASX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0809 · rust/crates/calculations/reporting/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/src/lib.rs.md)

Source Git blob: d44c243e2b413fed5e0630036d0ed3589c77b0e3. Companion SHA-256: b66aea086258d7da3919cfe129f27af692f9a9eae44eecee83802df4cbe0d84e.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/Cargo.toml): vimbai_reporting. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod analysis, L6](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/src/lib.rs#L6)
- [mod annual, L7](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/src/lib.rs#L7)
- [mod documents, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/src/lib.rs#L8)

### Implementation boundary

**Preserve:** Separate input, artifact, approval, publication and delivery. Require comparable owner cuts and currency.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Compare exact source cut and independent owner evidence; missing coverage is explicit. Verify stored artifact and current disclosure separately from generation or job signals.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
