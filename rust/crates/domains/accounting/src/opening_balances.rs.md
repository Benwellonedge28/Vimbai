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
