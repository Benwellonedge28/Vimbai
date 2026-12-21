<!-- Accessibility Channel Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the accessibility channel binding contract for Notifications `accessibility`. The pinned owner design declares `src/accessibility/accessibility_channel_binding.rs` at line 1052.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Render only qualified values under pinned template and approved locale. Escape inserted text and do not execute embedded expressions. Accessibility output, exact attached values and sensitive display exclusions survive transformations. Keep accessibility channel binding pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

# Integration

~~~text
approved templates and typed content
   ↓
Accessibility Channel Binding
   ↓
rendered recipient-scoped notification candidate
~~~

# Scalability

No semantic limit is imposed on eligible accessibility channel binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TemplateUnapproved`, `ArgumentInvalid`, `LocaleUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TemplateId`, `Edition`, `LocaleRef`, `InputSchema`, `ContentClassification`, `PayloadRef`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A template requiring an amount renders exact source value without changing it; a missing required argument blocks approval, and a private field excluded from the body is excluded from notifications and preview metadata. In the accessibility channel binding projection, assert the precise module-specific invariant above and that no owner state is mutated by inspecting this result.
