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
