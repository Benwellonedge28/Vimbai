# Group tax figures

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Tax of a group of companies, where the loss of one lowers the tax of another. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| Income, tax and what joining together saves | `group_tax_matches_the_service_and_offsets_losses` |
| No saving is shown until tax has been paid | `a_group_that_has_paid_nothing_reports_no_saving` |

Pinned source: [rust/crates/calculations/tax_reporting/src/group.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax_reporting/src/group.rs). Git blob `f41bde113ba8fb8edd45edd74d3f1a809b783dce`.

**Observed at the pin.** consolidate sums subsidiary income and tax paid, subtracts eliminations; consolidated base and modeled savings are floored.

**Implementation and preservation contract.** Preserve modeled vs paid meaning. No filing or permission to consolidate inferred.

**Acceptance and floor.** Profit100 loss40 elimination10 base50 at20 percent gives10 modeled; unpaid standalone reduces saving separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/tax_reporting/src/group.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/group.rs). Start at the pinned review anchor **struct Subsidiary**, line 9; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob f41bde113ba8fb8edd45edd74d3f1a809b783dce): Group calculation uses separate request/result types.

Proposed qualified behavior: Require effective membership, versioned exclusions and compatible quote and preserve unresolved consolidation difference.

Revision 48 source observation at 2187ba166dcc (blob f41bde113ba8fb8edd45edd74d3f1a809b783dce): Tax Reporting exposes its group result separately from domain postings.

Proposed protected behavior: Use a complete approved group cut and preserve original constituent balances.

Revision 23 source observation at 2187ba166dcc (blob f41bde113ba8fb8edd45edd74d3f1a809b783dce): The pinned group calculator provides a compatibility group rate default.

Proposed protected behavior: Require a declared group cut and approved currency treatment plus a complete eligible entity list. Preserve entities’ own liabilities and filed/paid states; a consolidation projection does not allocate or post in any entity Book. Ambiguous or missing entity evidence leaves group result incomplete.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/tax_reporting/src/group.rs:9` (`pub struct Subsidiary {`): Subsidiary record contains name, entity ID and jurisdiction as separate fields.

Reconciliation rule: Retain each constituent entity and fiscal edition in a calculated group snapshot; shared display names do not authorize merging constituents.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/tax_reporting/src/group.rs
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

Protected representation: Serialize stable entity/Book references, per-entity rate basis, reporting conversions and elimination decisions separately.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Two entity IDs with the same name and different jurisdiction fields remain separately traceable; no title-based merge occurs.

Proposed acceptance IDs TFX07, TFX10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC08, TC09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TX01, TX05, TX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0829 · rust/crates/calculations/tax_reporting/src/group.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/group.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/group.rs.md)

Source Git blob: f41bde113ba8fb8edd45edd74d3f1a809b783dce. Companion SHA-256: d4be598df50401f886c7a731dae610cc44400aab87f7c9f1b3fb9dd9c8e3b1d9.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/Cargo.toml): vimbai_tax_reporting. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct Subsidiary, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/group.rs#L9)
- [fn new, L20](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/group.rs#L20)
- [fn with_tax_paid, L38](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/group.rs#L38)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Compare exact source cut and independent owner evidence; missing coverage is explicit. Verify stored artifact and current disclosure separately from generation or job signals.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
