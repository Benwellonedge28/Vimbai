# Ownership

This file owns the localisation module surface contract for Notifications `localisation`. The planned target `src/localisation/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at pinned source line 1018.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Render only qualified values under pinned template and approved locale. Escape inserted text and do not execute embedded expressions. Accessibility output, exact attached values and sensitive display exclusions survive transformations. Expose only declared child interfaces: `date_display_binding.rs`, `language_preference.rs`, `locale_binding.rs`, `locale_resolution.rs`, `localisation_verification.rs`, `monetary_display_binding.rs`, `numeric_display_binding.rs`, `pluralisation_binding.rs`, `text_direction_binding.rs`, `timezone_display_binding.rs`, `translated_template.rs`, `translation_fallback.rs`, `translation_revision.rs`. Import does not render, publish, transmit or grant access.

Language presentation may change text but never underlying exact amount, currency or receipt status.

# Integration

```text
approved templates and typed content
   ↓
localisation module surface
   ↓
rendered recipient-scoped notification candidate
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible localisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TemplateUnapproved`, `ArgumentInvalid`, `LocaleUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TemplateId`, `Edition`, `LocaleRef`, `InputSchema`, `ContentClassification`, `PayloadRef`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Render the same notice in two locales. Stored exact USD amount and original accepted-unconfirmed state remain identical; only display format differs.

Original acceptance context: Apply [L](../../NOTIFICATIONS-ACCEPTANCE-156.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
