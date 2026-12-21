# Ownership

This file owns the fallback loop guard contract for Notifications `fallback`. The planned target `src/fallback/fallback_loop_guard.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1354.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:1354](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L1354).

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Durable intent and original identity anchor all retries. Unknown reply resolves from original ID; a callback is accepted only with independently qualified provider, expected recipient and payload revision. A successful inbox write is not an external receipt. Cancelled or expired work must not be replayed as an authorized send. Keep fallback loop guard pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

**File-specific invariant:** Repeated original notice or fallback lineage with unresolved delivery evidence cannot create another independent send. Ambiguous loop remains blocked.

# Integration

```text
qualified notification intent and owner responses
   ↓
fallback loop guard
   ↓
durable delivery state and verified recipient review
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible fallback loop guard work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnexpectedReceipt`, `OutcomeUnknown`, `Expired`, `PayloadConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `DeliveryId`, `OperationId`, `AttemptId`, `Scope`, `Outcome`, `ProviderReceipt`, `CurrentGrant`, `PayloadRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [N](../../NOTIFICATIONS-ACCEPTANCE-155.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fixture fallback lineage references original N twice and missing outcome; return duplicate/unresolved, no send.

Original acceptance trace: `rust/crates/platform/notifications/NOTIFICATIONS-ACCEPTANCE-155.md#n`. This is design qualification only; execution and owner acceptance remain NotRun.


## Candidate 128: canonical historical companion reconciliation (NotRun)

Fallback evidence history retains original request/attempt references and observed candidate profile labels. Missing coverage or repeated observation must not become another permitted fallback or successful result. This is retrospective metadata review, not prevention or invocation method. The [pinned owner tree](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L1354) specifies the single canonical companion. Prior bytes remain exact; no permission or actual action is made.

**Proposed file-specific acceptance (NotRun).** Synthetic attempts A1 and A2 cite the same original N1, candidate profile labels repeat and review budget metadata indicates incomplete coverage. Report duplicate observed profile and incomplete outcome, preserve both histories, no third attempt or notification.

### Archived historical semantics retained; proposed only

### Ownership

This file owns bounded nonrepeating fallback direction.

### Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

### Invariants

Revision 65 source observation at 2187ba166dcc (blob b0a1385ab7061f955e4c91fdcafaa000cda3c3d8): Planned module named on line 1354 of the pinned master; no implementation at this path.
Proposed qualified behavior: Keep original pending identity, prevent provider loops by visited approved revisions and bounded attempts; stop on revocation.

### Integration

```text
authorized scoped connector or event evidence
   ↓
bounded nonrepeating fallback direction
   ↓
qualified consumer or delivery boundary
```

### Scalability

No semantic limit is imposed on eligible observations or deliveries. Bound storage, processing and retransmission explicitly without silent truncation.

### Determinism

Pin stable identity, effective policy, payload type, version and ordering.

### Resource safety

Use Safe Rust, checked bounds, backpressure and active generation fencing.

### Errors

Distinguish invalid, unauthorized, conflict, incomplete and unknown outcome.

### Serialization

Encode scoped producer, intent and audience identities, policy/version, digest, generation and independent receipt/outcome class.

### Testing

Proposed acceptance IDs ECX05, ECX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/fallback/fallback_loop_guard.rs is named in **rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md**, line 1354. No Rust implementation exists at the pinned path.
