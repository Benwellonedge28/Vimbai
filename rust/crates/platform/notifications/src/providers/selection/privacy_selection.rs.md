# Ownership

This file owns the privacy selection contract for Notifications `providers/selection`. The planned target `src/providers/selection/privacy_selection.rs` appears in the [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 1174.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:1174](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L1174).

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

A channel or provider is selected only under current policy and approved scope. Request acceptance is not proof of final or intended-recipient delivery. External transport, inbox write and human read are separate states. Do not fall back to another recipient or channel implicitly. Apply explicit purpose and current audience controls to privacy selection. Protected existence, aggregate and attachment metadata cannot leak after denial.

**File-specific invariant:** Provider selection metadata is not release permission. Missing matching current privacy qualification leaves candidate unavailable; do not default to less-restrictive channel.

# Integration

```text
approved communication request and scoped endpoints
   ↓
privacy selection
   ↓
approved delivery provider and outcome intake
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible privacy selection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityMissing`, `ChannelDenied`, `ProviderUnqualified`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ProviderId`, `Channel`, `CapabilityEdition`, `RecipientRef`, `EndpointRef`, `NotificationId`, `OperationId`, `ProviderOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M](../../../NOTIFICATIONS-ACCEPTANCE-155.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fixture provider P1 qualified projection absent and P2 has different scope observation. Return unavailable rather than substitute provider; no payload sent.

Original acceptance trace: `rust/crates/platform/notifications/NOTIFICATIONS-ACCEPTANCE-155.md#m`. This is design qualification only; execution and owner acceptance remain NotRun.
