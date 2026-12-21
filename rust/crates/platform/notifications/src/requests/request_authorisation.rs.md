# Ownership

This file owns the request authorisation contract for Notifications `requests`. The planned target `src/requests/request_authorisation.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 595.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:595](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L595).

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Separate source event, content render, permission, durable delivery intent and requested dispatch. Require individualized delivery state for fanout and recheck scope on offline resume. Candidate text and simulations cannot send communications. Qualify request authorisation against current authority for the exact audience and artifact edition. A stale grant or review cannot authorize a new effect.

**File-specific invariant:** Notification request requires independently supplied matching current owner-scope result. Missing authority observation returns refusal before creating a delivery record or exposing contents.

# Integration

```text
approved outgoing communication description
   ↓
request authorisation
   ↓
authorized notification candidate and deferred handoff
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible request authorisation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InputIncomplete`, `SourceScopeMismatch`, `AuthorityRevoked`, `IntentUncommitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `PayloadEdition`, `OriginRef`, `IntentId`, `Scope`, `ChannelPlan`, `RecipientRef`, `ApprovalReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [Q](../../NOTIFICATIONS-ACCEPTANCE-155.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Mock notice request for scope B has qualification for A only. Return ScopeMismatch; neither fixture inbox changes, no notification sent.

Original acceptance trace: `rust/crates/platform/notifications/NOTIFICATIONS-ACCEPTANCE-155.md#q`. This is design qualification only; execution and owner acceptance remain NotRun.
