# Group model fixtures

Pinned source: [rust/crates/calculations/group_accounting/src/tests.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/tests.rs). Git blob `75b7c8ee406bcf48ea5990696075a17716002a5b`.

**Observed at the pin.** Parity tests pin partner losses and zero shares, retirement, goodwill, acquisition/bargain, impairment, pension and caller-source consolidation.

**Implementation and preservation contract.** Preserve intentional different behavior and scope; source test names are not Pass.

**Acceptance and floor.** Execute exact candidate fixtures, retain negative residual and no-loss impairment and separate caller-source branch.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/group_accounting/src/tests.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/group_accounting/src/tests.rs). Start at the pinned review anchor **fn partnership_allocation_matches_the_service**, line 14; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/group_accounting/src/tests.rs:14` (`fn partnership_allocation_matches_the_service`): The regression test names legacy partnership allocation behavior as a specific comparison fixture.

Revision 25 source observation at 2187ba166dcc (blob 75b7c8ee406bcf48ea5990696075a17716002a5b): The pinned test module proves compatibility fixtures, not effective accounting treatment or execution.

Proposed protected behavior: Add synthetic exact cross-currency, stale snapshot, missing child entity and unbalanced divestiture cases. Require zero effects in constituent ledgers throughout group composition.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Record input case identity and exact expected response schema separately from parity numeric values, distinguishing numerical equality from complete fixture coverage.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/group_accounting/src/tests.rs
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

Protected representation: Persist only deterministic synthetic fixtures and approved owner-result simulators; proposed checks are not runtime results.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Use mock comparison with correct numeric result but missing one expected field and another complete case; first fails structural parity and second retains its own observed result status.

Proposed acceptance IDs GC01, GC05, GC08, GC12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0756 · rust/crates/calculations/group_accounting/src/tests.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/group_accounting/src/tests.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/group_accounting/src/tests.rs.md)

Source Git blob: 75b7c8ee406bcf48ea5990696075a17716002a5b. Companion SHA-256: fbd18d289c26c2c4d87a69c45d4488ee6452957a0b62d53b29448b95efd98494.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/group_accounting/Cargo.toml): vimbai_group_accounting. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn partnership_allocation_matches_the_service, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/group_accounting/src/tests.rs#L14)
- [fn a_loss_is_floored_and_the_partners_are_not_charged_it, L47](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/group_accounting/src/tests.rs#L47)
- [fn equal_split_when_no_shares_are_given, L63](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/group_accounting/src/tests.rs#L63)

Local test declarations located: 14; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
