# Ownership

This file owns the accessibility module surface contract for Notifications `accessibility`. The planned target `src/accessibility/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at pinned source line 1044.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Render only qualified values under pinned template and approved locale. Escape inserted text and do not execute embedded expressions. Accessibility output, exact attached values and sensitive display exclusions survive transformations. Expose only declared child interfaces: `accessibility_channel_binding.rs`, `accessibility_preference.rs`, `accessibility_verification.rs`, `accessible_content.rs`, `audio_notification_binding.rs`, `haptic_notification_binding.rs`, `plain_language_content.rs`, `screen_reader_content.rs`, `visual_indicator_binding.rs`. Import does not render, publish, transmit or grant access.

Accessible rendering preserves notice evidence grade and omits fields not admitted in the main view.

# Integration

```text
approved templates and typed content
   ↓
accessibility module surface
   ↓
rendered recipient-scoped notification candidate
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible accessibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TemplateUnapproved`, `ArgumentInvalid`, `LocaleUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TemplateId`, `Edition`, `LocaleRef`, `InputSchema`, `ContentClassification`, `PayloadRef`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Screen-reader label for accepted-unconfirmed notice says confirmation pending and excludes a private attachment name withheld from body.

Original acceptance context: Apply [L](../../NOTIFICATIONS-ACCEPTANCE-156.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
