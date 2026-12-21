# suspense.rs design contract

**Contract:** TRUST6-038 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/suspense.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Prepare governed exact reclassification proposal with source item revision and reason; preserve original movement and delegate posting.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

SuspenseReclassificationStale prevents conflicting resolution. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-038-A1

Second proposal at same original revision loses after first confirmed effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Linked partial suspense clearance

### Ownership

This file owns qualified application of a clearing to a specific suspense item.

### Does not own

This file does not own choosing a destination silently, paying funds, or owning posting receipts.

### Invariants

Legacy clear_suspense creates a journal and can synthesize a human reference from date/account/amount. Qualified clearance binds a stable original suspense item, expected available amount and approved account. Same amount/date can refer to distinct items; only matched Ledger Services receipt changes outstanding. Competing clears cannot exceed remaining value.

### Integration

~~~text
Original suspense item and authorized correction
   ↓
Linked partial suspense clearance
   ↓
Reconciliation and ledger-confirmed balances
~~~

### Scalability

Stream items and evidence by frozen cutoff; missing readback must not shrink an unresolved balance.

### Determinism

Pin line/item IDs and original effect, not caption or date, across retry.

### Resource safety

Use exact arithmetic and guarded amount admission; keep prior cleared amounts immutable when reversing.

### Errors

ClearanceExceedsRemaining, ReceiptUnresolved, SuspenseScopeMismatch.

### Serialization

Item and approved destination IDs, original effect, exact cleared and residual Money, receipt and cutoff.

### Testing

**Proposed; NotRun.** USD 100 item and USD 60 authorized clear remain USD 100 until posting verification, then USD 40. Replay cannot clear twice; another same-date item is independent.


---

## Candidate 111: planned canonical flat-root migration design

# Ownership

This file owns the planned `src/suspense/mod.rs` responsibility in the [Accounting design](../ACCOUNTING-DESIGN.md). Separate discrepancy observation, suspense posting, investigation, clearance and viewing of residual.

The Rust file is not present at the pinned baseline. [Current suspense.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/suspense.rs): The current clear route checks period and target account, then posts a pair of lines. Its default reference uses date, account and amount; qualified clearance also needs the underlying unresolved item identity.

Future planned module rust/crates/domains/accounting/src/suspense/mod.rs represented here in existing flat source companion; no parallel root or runtime migration. [Pinned master](../ACCOUNTING-DESIGN.md) line 1453.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Separate discrepancy observation, suspense posting, investigation, clearance and viewing of residual. Inputs carry the relevant `InvestigationId, EffectId, AccountId, ApprovalRevision, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Suspense facade composes unresolved facts, candidate explanation and verified clearance as distinct typed records. Exact direct child designs: `classification.rs.md`, `clearance.rs.md`, `investigation.rs.md`, `recognition.rs.md`, `reporting.rs.md`, `unresolved_items.rs.md`.

# Integration

```text
Verified unresolved balance and linked clearance approval
   ↓
Accounting suspense/mod
   ↓
Suspense position or accounting intent
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Unknown original residual, excessive clearing or stale approval. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `InvestigationId, EffectId, AccountId, ApprovalRevision, Money` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Synthetic USD50 open and observed partial clearance USD20 retain USD30 unresolved and original cut intact.

Run [ACC105-13](../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-13) plus a module-specific test for the following rule: Separate discrepancy observation, suspense posting, investigation, clearance and viewing of residual. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.
