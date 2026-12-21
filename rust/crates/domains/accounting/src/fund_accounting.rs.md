# fund_accounting.rs design contract

**Batch 065 implementation handoff reconciliation.** Existing fund records and transfers retain their legacy semantics; the proposed restricted-capacity calculation requires independent basis and authority. See [operation contracts](../../../../../review/BATCH-065-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-065-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST7-046 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/fund_accounting.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind fund, restriction, exact amount and source evidence; distinguish transfers from newly recognized resources.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

FundRestrictionViolation refuses reclassification. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-046-A1

Restricted to unrestricted transfer requires independent release approval. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Fund projection does not create spendable funds

### Ownership

This file owns Exact restricted-fund presentation.

### Does not own

This file does not own Holding, transferring or assigning funds.

### Invariants

Compute admitted scope only. Unassigned amount is a distinct projection and restriction remains separate from balance.

### Integration

~~~text
Fund transactions plus approved coverage
   ↓
Fund projection does not create spendable funds
   ↓
Fund reports
~~~

### Scalability

Page source transactions by fund and cut.

### Determinism

Pin attribution and status filters.

### Resource safety

No virtual income for missing evidence.

### Errors

UnassignedFunding, CoverageIncomplete.

### Serialization

Source and exact totals with restriction references.

### Testing

**Proposed; NotRun.** Of USD100, USD80 evidenced and USD20 unassigned; never publish USD20 as applied.


## Candidate 121: future owner-local module boundary (design-only; NotRun)

The live flat source `src/fund_accounting.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md` line 1320; direct owner-local child documentation verified: fund.rs, restricted_funds.rs, unrestricted_funds.rs, endowments.rs, grants/mod.rs, interfund_transactions.rs, fund_balances.rs, reporting.rs. The migration is blocked until source, consumers and acceptance pass independently.

Fund accounting root separates fund classification, sourced grant records, restrictions and independent receipt evidence; records do not authorize movement.

Proposed acceptance (NotRun): Two synthetic grant records carry equal amounts but one is pledged and one links receipt, and fund IDs differ; reader shows separate markers without release or ledger action.

Named existing case: `ACC103-07` (NotRun).

### Ownership

This file owns the `fund_accounting/mod` Accounting contract for the fund and public accounting reader. Planned source: `rust/crates/domains/accounting/src/fund_accounting/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

### Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

### Invariants

Expose restricted fund accounting under owner facts, not fund custody or transfers.

Group qualification: Restricted, approved, received and posted need distinct proof.

### Integration

```text
fund owner restrictions and observed movements
   ↓
rust/crates/domains/accounting/src/fund_accounting/mod.rs
   ↓
fund and public accounting reader
```

Logical roles: FundId, RestrictionEdition, ExactPosition, DurableEffect. These are contract roles, not existing signatures or data types at this pin.

### Scalability

No semantic limit is imposed on eligible scoped `fund_accounting` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

### Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

### Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

### Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

### Serialization

Carry FundId, RestrictionEdition, ExactPosition, DurableEffect with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

### Testing

[ACC103-07 acceptance](../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.
