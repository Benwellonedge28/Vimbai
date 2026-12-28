# doubtful.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A provision for customers who may not pay, by grade and by days late.

| Rule | Where it is tested |
| --- | --- |
| A provision made without entries is worked out from the customers and recorded. Before 2026-12-26 it was recorded as 0.00 | `a_provision_without_entries_records_what_was_worked_out` |
| Every customer is counted. If one cannot be read, nothing is changed | `a_debtor_that_cannot_be_read_stops_the_calculation_before_anything_is_changed` |
| An entry with an amount that cannot be read is an error; it is not left out | `a_provision_without_entries_records_what_was_worked_out` |

**Batch 073 implementation handoff reconciliation.** Legacy risk grades and fixed rates remain observable, not automatic authorized impairment, statutory result or Ledger posting. See [operation contracts](../../../../../review/BATCH-073-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-073-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST8-084 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/src/doubtful.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind exact observed exposures and qualified estimation basis; don't equate an estimate with realized write-off or settled receipt.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DoubtfulPopulationIncomplete produces provisional estimate only. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-084-A1

Omit required debtor band and emit coverage gap, not certified allowance. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Separate reviewed collection risk from booked allowance

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `257767138becd7e89e7102fc70f744081bd5e1f1`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Receivables assessment and Accounting interpretation

**Typed input and preconditions:** Selected cut, age facts, policy/version, exact source amounts and reviewer evidence; pinned grades through ageing or caller assessment and sums proposed entries..

**Required result:** Review produces exact candidate only. Verify historical review cutoff independently and mark posted on owner receipt alone.

**Failure/no-effect boundary:** A tag, amount or manual grade cannot alter live AR or allowance.

**Acceptance cases (NotRun):**

- B113-14-A: Doubtful flag and balance100 with no posting leaves both untouched.
- B113-14-B: Subsequent credit20 affects a new review basis80 without rewriting prior published review.


## recorded provision list and scoped coverage

### Ownership

This file owns the recorded provision list and scoped coverage for this scoped source reader. Retain existing compatibility behavior at pinned source line 255.

### Does not own

This file does not own creating business effects, approving accounting treatment, changing owner records or deciding a real customer outcome.

### Invariants

The pinned result returns provisions plus number of records in returned list. Preserve list and count for existing consumers; count describes returned rows, not independently proven whole-book coverage or journal posting.

### Integration

~~~text
Synthetic scoped reader input and existing archive compatibility evidence
   ↓
recorded provision list and scoped coverage
   ↓
Qualified read result and local compatibility harness
~~~

### Scalability

Surface incomplete coverage at the configured read budget; do not silently invent unseen rows.

### Determinism

Freeze scope, request and source cutoff; retain independent evidence for each observed result.

### Resource safety

Use safe Rust, read-only fixture stores and bounded work. Trigger no third-party effects.

### Errors

Separate missing owner input, incompatible scope and incomplete coverage from a known empty read.

### Serialization

Preserve the original shape; qualify cut, content and observed coverage separately. No new source mutation.

### Testing

**Proposed; NotRun.** Use a synthetic list reporting two records and an unobserved final page. Verify count two and explicit incomplete coverage; another book with matching display label supplies no row in this scope.
