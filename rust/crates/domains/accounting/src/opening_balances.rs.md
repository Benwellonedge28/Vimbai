# opening_balances.rs design contract

**Batch 063 implementation handoff reconciliation.** Preserve existing exact OPENING behavior and separate native atomic-receipt route from fallback; new migration requires qualified evidence and capability. See [operation contracts](../../../../../review/BATCH-063-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-063-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST6-035 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/opening_balances.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Qualify import identity, effective date, source cut, mapping and control totals before posting proposal; original owner resolves lost outcomes.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

OpeningBalanceMismatch blocks submission. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-035-A1

Declared 100 and mapped 99 generate no posting intent accepted by owner. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Verify exact carry-forward at original cut

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `14bc686177f32611d599052182b4cf9d92708632`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting migration owns mapping; ledger owner applies effect.

**Typed input and preconditions:** BookScope, BusinessDate, ChartRevision, OriginCutRef, exact asset/liability/equity lines with stable IDs, OpId and request digest.

**Required result:** Validate and atomically post balanced mapped opening balances under one verified receipt. Exact same replay resolves original receipt; preserve old compatibility checks.

**Failure/no-effect boundary:** Invalid mapping, currency mismatch or incomplete prior cut prevents protected opening. No inference from a mere closing label.

**Acceptance cases (NotRun):**

- B104-11-A: Same operation with a different source cut is conflict and does not alter balances.
- B104-11-B: A revenue line among otherwise valid opening inputs refuses the protected batch.


## Batch 105 readiness rider: Keep opening and corrective postings distinct

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `14bc686177f32611d599052182b4cf9d92708632`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting maps opening set; Ledger Services verifies effects.

**Typed input and preconditions:** OpeningSetId, OriginCut, OriginalReceipt and optional reversal receipt, AccountMapRevision, exact amounts and input digest..

**Required result:** Verify each existing durable posting once and preserve compensating lines separately; compare exact trial balance at aligned cut.

**Failure/no-effect boundary:** Unproved receipt links or irreversible mapping block production. No net-only replacement, fresh journals, or synthetic receipts.

**Acceptance cases (NotRun):**

- B105-10-A: Original opening USD100 and qualified reverse USD100 yield net0 with two retained effects.
- B105-10-B: Same opening ID and changed original input digest conflicts, even if resulting balances match.


## Opening set and receipt must independently reconcile

### Ownership

This file owns Balanced exact opening postings.

### Does not own

This file does not own Inventing balancing values.

### Invariants

Mismatched set refused; never spread missing value as rounding. Match independently verified source identities as well as totals.

### Integration

~~~text
Approved scoped import set
   ↓
Opening set and receipt must independently reconcile
   ↓
Ledger and trial balance
~~~

### Scalability

Validate complete ordered set.

### Determinism

Freeze native values and source versions.

### Resource safety

No partial qualified opening claim.

### Errors

UnbalancedOpeningSet, CoverageIncomplete.

### Serialization

Source rows and original receipt.

### Testing

**Proposed; NotRun.** Equal totals with a wrong account ID fail the backend gate.


## Future owner-local planned module boundary (NotRun)

Preserve the sole active source and its behavior at `rust/crates/domains/accounting/src/opening_balances.rs`. The following exact planned facade at pinned design line 1444 documents a possible future split, not a runtime migration or second active module. Its direct interfaces are preparation.rs, account_mapping.rs, validation.rs, supporting_evidence.rs, posting.rs, reconciliation.rs. All child contracts are present in their owner planned directories. This facade describes metadata only; no financial, registry, security, or authority effect follows from importing the surface.

Proposed owner-local qualification (NotRun): An imported opening snapshot is present without an independently qualified baseline receipt, retain proposed status and do not count it as ledger state.

Archived historical acceptance: - **ACC102-05 (NotRun).** Given: Opening debits and credits both total USD 500. A supplier balance was mapped to the wrong stable account ID. Expected: Block cutover despite exact totals. Preserve staged prior states and require verified source mapping and independent readback.

### Ownership

This file owns the `opening_balances/mod` Accounting contract for the opening-position owner and Ledger Services. Planned source: `rust/crates/domains/accounting/src/opening_balances/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

### Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

### Invariants

Expose staged opening-position preparation and verification without bypassing journal authority.

Group qualification: Unchanged totals do not verify mappings or justify cutover.

### Integration

```text
authorized historical source and approved exact account mappings
   ↓
rust/crates/domains/accounting/src/opening_balances/mod.rs
   ↓
opening-position owner and Ledger Services
```

Logical roles: SourceCut, AccountMap, Position, EffectReference. These are contract roles, not existing signatures or data types at this pin.

### Scalability

No semantic limit is imposed on eligible scoped `opening_balances` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

### Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

### Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

### Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

### Serialization

Carry SourceCut, AccountMap, Position, EffectReference with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

### Testing

[ACC102-05 acceptance](../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/accounting/src/opening_balances.rs` to the master-planned future façade `rust/crates/domains/accounting/src/opening_balances/mod.rs` (master `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md:1444`). The current flat module remains the single active implementation. Current source SHA-256: `b7781941b25283eddd6d726a6bab5b5072d22276ad05554abf80ea7885d45901`, predecessor design SHA-256: `1620e89a4b1f745703395ce1d852faad3f1208c62b8703f421d108bab7952989`. The current owner contract describes: Qualify import identity, effective date, source cut, mapping and control totals before posting proposal; original owner resolves lost outcomes.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 6 of 6 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `opening_balances.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `committed_opening_balance` (L227), `post_opening_balances` (L246), `opening_balances` (L378).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
opening_balances flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`preparation.rs.md`](opening_balances/preparation.rs.md) (SHA-256 `bd887f6a7aa4e8b80fbf5a9f19f600d42c07b015dd92678b1d92014be6b3ecdc`).
- [`account_mapping.rs.md`](opening_balances/account_mapping.rs.md) (SHA-256 `ae9fccbcbca99889c9dce6d493ed41f18217b0be39b2e912a4c5b7661f10b471`).
- [`validation.rs.md`](opening_balances/validation.rs.md) (SHA-256 `91be08eed448b6cb203b2c58c09323e7c2855c863bb70fcb97fdb6084bbdb4f7`).
- [`supporting_evidence.rs.md`](opening_balances/supporting_evidence.rs.md) (SHA-256 `484ad5dd48e7b431a2eddf10e3371062c0f97ecd78adbd6789e4d20749555f36`).
- [`posting.rs.md`](opening_balances/posting.rs.md) (SHA-256 `49629277392aa3fd4ec9ac58f6661c22e07da7b253e8480ef9a5a6560ba0ff69`).
- [`reconciliation.rs.md`](opening_balances/reconciliation.rs.md) (SHA-256 `7b27339788c267f96cb521d9d395699522a544412252b4429a263ea8f12f4551`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-4306 (NotRun).** Compare the pinned `committed_opening_balance` declaration at source line 227 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `what_a_business_already_had_and_owed_opens_its_books`, `an_opening_set_that_does_not_balance_is_refused_and_names_the_difference`, `there_is_one_first_day_so_a_second_set_is_refused`, `an_account_the_chart_does_not_keep_is_refused_by_name`, `a_line_that_states_both_sides_or_neither_is_refused`, `an_account_stated_twice_is_refused_because_one_figure_means_one_net`, `an_opening_set_with_no_lines_or_no_day_states_nothing`, `a_books_first_day_is_read_back_and_an_empty_one_says_so_plainly` No source migration, build, or runtime acceptance was performed.
