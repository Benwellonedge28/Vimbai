# Ownership

This file owns the fallback authorisation contract for Notifications `fallback`. The planned target `src/fallback/fallback_authorisation.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1351.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:1351](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L1351).

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Durable intent and original identity anchor all retries. Unknown reply resolves from original ID; a callback is accepted only with independently qualified provider, expected recipient and payload revision. A successful inbox write is not an external receipt. Cancelled or expired work must not be replayed as an authorized send. Fallback requires an independently eligible channel and recipient consent under current scoped purpose; accepted, unknown and failed attempts must be distinguished.

**File-specific invariant:** Fallback request needs independently supplied current channel and scope qualification. Prior attempted route or unknown delivery outcome cannot authorize a different release.

# Integration

```text
qualified notification intent and owner responses
   ↓
fallback authorisation
   ↓
durable delivery state and verified recipient review
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible fallback authorisation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Fixture original delivery outcome Unknown, fallback channel lacks matching qualification. Block and no alternate send.

Original acceptance trace: `rust/crates/platform/notifications/NOTIFICATIONS-ACCEPTANCE-155.md#n`. This is design qualification only; execution and owner acceptance remain NotRun.


## Candidate 128: canonical historical companion reconciliation (NotRun)

Prior historical fallback requirement preserves original attempt and source purpose/channel profile evidence. An uncertain original result or absent current independently supplied review is unqualified; never infer alternate delivery or permission from a suggestion. The [pinned owner tree](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L1351) specifies the single canonical companion. Prior bytes remain exact; no permission or actual action is made.

**Proposed file-specific acceptance (NotRun).** Mock N1/A1 timeout and provider result absent, candidate fallback review references different profile edition; report unresolved original attempt and fallback unqualified, no sends, no authority changes.

### Archived historical semantics retained; proposed only

### Ownership

This file owns channel and recipient qualification.

### Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

### Invariants

Revision 75 source evidence: Planned module; absent at the pin. NOTIFICATIONS-DESIGN.md line 1351 specifies src/fallback/fallback_authorisation.rs.

Required behavior: Require explicit allowed target channel and purpose. Visual share suggestion is not permission to deliver.

Revision 65 source observation at 2187ba166dcc (blob b0a1385ab7061f955e4c91fdcafaa000cda3c3d8): Planned module named on line 1351 of the pinned master; no implementation at this path.
Proposed qualified behavior: Require independently authorized fallback purpose and data class; no downgrade from secure channel based on default registration.

### Integration

```text
authorized scoped connector or event evidence
   ↓
channel and recipient qualification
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

Proposed acceptance IDs ECX05, ECX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

IN75-06 (NotRun): Provider call times out after a possible send and fallback channel has lower confidentiality. Expected: Keep outcome unknown and reconcile the same attempt. Do not fallback until independently authorized and safe to avoid duplicates.


---

**Planned file contract; NotRun.** src/fallback/fallback_authorisation.rs is named in **rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md**, line 1351. No Rust implementation exists at the pinned path.


##### Revision 75: Fallback Authorisation For Notifications

**Planned; NotRun.** `src/fallback/fallback_authorisation.rs` is absent from `2187ba166dcc`; see [NOTIFICATIONS-DESIGN.md](../../NOTIFICATIONS-DESIGN.md), pinned blob `b0a1385ab7061f955e4c91fdcafaa000cda3c3d8`, line 1351.

Require explicit allowed target channel and purpose. Visual share suggestion is not permission to deliver.

Acceptance: IN75-06 (NotRun): Provider call times out after a possible send and fallback channel has lower confidentiality. Expected: Keep outcome unknown and reconcile the same attempt. Do not fallback until independently authorized and safe to avoid duplicates.
