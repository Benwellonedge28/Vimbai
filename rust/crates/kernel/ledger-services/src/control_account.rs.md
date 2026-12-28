# control_account.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Errors found when a control account is compared with its ledger.

| Rule | Where it is tested |
| --- | --- |
| The summary adds up every error, and a variance that cannot be read is an error | `the_summary_adds_up_every_error_and_refuses_a_variance_it_cannot_read` |

**Contract:** TRUST6-113 · **Owner lane:** Ledger Services · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/control_account.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Keep reconciliation snapshots and pending versus resolved cases separate. Existing diagnostic tolerance cannot authorize journal imbalance.

## Boundary and compatibility

Services remains consumer-independent. It supplies scoped routing, diagnostic and orchestration services without replacing the Ledger Core rules or owner receipt. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ControlAccountScopeDenied yields no mutation or unrelated report. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-113-A1

Resolve a pending break; its snapshot remains and sum changes without Ledger posting. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Require comparable reconciliation cuts for close

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `1394db2749f4ea1afa54514260ba437fffc2a7bd`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ledger Services and subledger issue their own balance evidence; Accounting applies close rule.

**Typed input and preconditions:** BookScope, AccountId, Currency, aligned control and subledger cuts, exact balances, tolerance policy and blocking exception set.

**Required result:** Return exact difference and VerifiedMatch or PolicyAcceptedDifference only when scope and completeness match and blocking exceptions resolved.

**Failure/no-effect boundary:** Legacy missing values default to zero and threshold is fixed; neither behavior qualifies proof of readiness.

**Acceptance cases (NotRun):**

- B104-15-A: Omission on both sides is Incomplete even if legacy computes zero difference.
- B104-15-B: Exact zero on verified cuts with unresolved blocking exception is not cleared.


## Batch 110 readiness rider: Compare exact gap separately from legacy reconciliation

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `1394db2749f4ea1afa54514260ba437fffc2a7bd`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ledger Services and subledger owners

**Typed input and preconditions:** Scoped exact balances, old tolerance policy and snapshot receipt; pinned legacy reconciliation can label a sub-cent gap reconciled..

**Required result:** Keep original displayed verdict and cut, alongside exact gap and current parity eligibility. Corrections generate new evidence rather than rewriting old reports.

**Failure/no-effect boundary:** A legacy tolerance result cannot certify identical reconstructed balances.

**Acceptance cases (NotRun):**

- B110-17-A: Ledger 100.000 and subledger 100.005 retain legacy result and explicit gap magnitude 0.005.
- B110-17-B: Fixing discrepancy today keeps earlier source report immutable.


## Control reconciliation basis, open items and tie evidence

### Ownership

This file owns scoped control-account difference and reconciliation evidence status.

### Does not own

This file does not own automatic matching by amount, authorization of adjustment or ledger posting.

### Invariants

Legacy reconcile_control_account treats sub-cent differences as reconciled. Qualified status requires both scope-aligned side cuts, unique links, covered constituent records and policy-qualified residual treatment. Equal monetary balances with open ambiguous items are ReconciliationPending, not complete. Numeric tolerance may describe variance only.

### Integration

~~~text
Control account cut, subledger cut and open item evidence
   ↓
Control reconciliation basis, open items and tie evidence
   ↓
Reconciliation review and Accounting reports
~~~

### Scalability

Stream both populations at pinned cut, proving complete coverage before reporting qualified status.

### Determinism

Order-independent evidence matching with explicit policy and currency/measurement basis.

### Resource safety

Never hide open breaks with defaults; require exact Money and authorized coverage checks.

### Errors

UnmatchedOpenItems, ToleranceOnly, SnapshotMismatch.

### Serialization

Control/subledger cuts, exact difference, tolerance policy, unresolved item IDs and receipt status.

### Testing

**Proposed; NotRun.** Two USD 75 candidate links remain ambiguous regardless of row order. Zero total difference cannot close the report while either link is unresolved.
