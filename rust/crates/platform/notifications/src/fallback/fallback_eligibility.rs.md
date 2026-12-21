<!-- Qualified fallback selection; planned design only, no implementation claimed. -->

# Ownership

This file owns evaluating stated fallback policy against scoped endpoint and original attempt status.

# Does not own

This file does not own executing fallback or inventing retry authority.

# Invariants

Do not pick disabled/stale endpoints or treat unconfirmed acknowledgment as safe to repeat.

# Integration

~~~text
Original attempt, policy and current endpoint status
   ↓
Qualified fallback selection
   ↓
Fallback authorization planner
~~~

# Scalability

Page permitted alternatives only.

# Determinism

Use declared priority and pinned policy revision.

# Resource safety

Never enumerate unrelated contact details.

# Errors

EndpointStale and OriginalOutcomeUnknown block fallback.

# Serialization

Keep endpoint refs and policy/eligibility reasons without raw addresses.

# Testing

**Proposed; NotRun.** Accepted-unconfirmed original plus stale alternative means no fallback dispatch.


## Candidate 128: canonical historical companion reconciliation (NotRun)

Canonical fallback catalogue owns historical candidate-profile eligibility evidence, not a retry mechanism. Preserve original logical notification and attempt, exact scope/version, and externally recorded qualification label without inferring actual delivery or permission. The [pinned owner tree](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L1350) specifies the single canonical companion. Prior bytes remain exact; no permission or actual action is made.

**Proposed file-specific acceptance (NotRun).** Original N1/A1 has unknown outcome, candidate profile version v2 but historical evidence v1. Report eligibility unqualified, preserve A1 identity and no fallback or resend.

### Archived historical semantics retained; proposed only

### Ownership

This file owns the fallback eligibility contract for Notifications `fallback`. The planned target `src/fallback/fallback_eligibility.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1350.

### Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

### Invariants

Durable intent and original identity anchor all retries. Unknown reply resolves from original ID; a callback is accepted only with independently qualified provider, expected recipient and payload revision. A successful inbox write is not an external receipt. Cancelled or expired work must not be replayed as an authorized send. Keep fallback eligibility pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

### Integration

```text
qualified notification intent and owner responses
   ↓
fallback eligibility
   ↓
durable delivery state and verified recipient review
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

### Scalability

No semantic limit is imposed on eligible fallback eligibility work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `UnexpectedReceipt`, `OutcomeUnknown`, `Expired`, `PayloadConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `NotificationId`, `DeliveryId`, `OperationId`, `AttemptId`, `Scope`, `Outcome`, `ProviderReceipt`, `CurrentGrant`, `PayloadRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [N](../../NOTIFICATIONS-ACCEPTANCE-155.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
