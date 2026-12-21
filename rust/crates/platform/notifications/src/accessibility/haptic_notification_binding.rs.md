<!-- Haptic Notification Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the haptic notification binding contract for Notifications `accessibility`. The pinned owner design declares `src/accessibility/haptic_notification_binding.rs` at line 1051.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Render only qualified values under pinned template and approved locale. Escape inserted text and do not execute embedded expressions. Accessibility output, exact attached values and sensitive display exclusions survive transformations. Carry haptic notification binding with the exact qualified accessibility record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
approved templates and typed content
   ↓
Haptic Notification Binding
   ↓
rendered recipient-scoped notification candidate
~~~

# Scalability

No semantic limit is imposed on eligible haptic notification binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TemplateUnapproved`, `ArgumentInvalid`, `LocaleUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TemplateId`, `Edition`, `LocaleRef`, `InputSchema`, `ContentClassification`, `PayloadRef`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A template requiring an amount renders exact source value without changing it; a missing required argument blocks approval, and a private field excluded from the body is excluded from notifications and preview metadata. In the haptic notification binding projection, assert the precise module-specific invariant above and that no owner state is mutated by inspecting this result.
