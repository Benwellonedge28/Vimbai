<!-- Accessibility / plain language content; planned design only, no implementation claimed. -->

# Ownership

This file owns the plain language content contract for Notifications `accessibility`. The planned target `src/accessibility/plain_language_content.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1048.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome. No protected effect is executed here.

# Invariants

Render only qualified values under pinned template and approved locale. Escape inserted text and do not execute embedded expressions. Accessibility output, exact attached values and sensitive display exclusions survive transformations. Carry plain language content with the exact qualified accessibility record. Do not infer another scope, source revision or owner outcome. This record only describes qualified local inbox or preference history. It does not send, queue, route or resume any message.

# Integration

~~~text
approved templates and typed content
   ↓
Accessibility / plain language content
   ↓
rendered recipient-scoped notification candidate
~~~

# Scalability

No semantic limit is imposed on eligible plain language content work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TemplateUnapproved`, `ArgumentInvalid`, `LocaleUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TemplateId`, `Edition`, `LocaleRef`, `InputSchema`, `ContentClassification`, `PayloadRef`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/accessibility/plain_language_content.rs, use an isolated fixture for this contract: Carry plain language content with the exact qualified accessibility record. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
