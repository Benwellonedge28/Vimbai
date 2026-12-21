<!-- Src Templates Rendering module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named rendering module interfaces, including `body_rendering.rs`, `channel_rendering.rs`, `conditional_rendering.rs`, `locale_rendering.rs`, `rendering_receipt.rs`, `safe_escaping.rs`, `subject_rendering.rs`. The pinned owner design declares `src/templates/rendering/mod.rs` at line 960.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Render only qualified values under pinned template and approved locale. Escape inserted text and do not execute embedded expressions. Accessibility output, exact attached values and sensitive display exclusions survive transformations. Expose only declared child interfaces: `body_rendering.rs`, `channel_rendering.rs`, `conditional_rendering.rs`, `locale_rendering.rs`, `rendering_receipt.rs`, `safe_escaping.rs`, `subject_rendering.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `body_rendering.rs`, `channel_rendering.rs`, `conditional_rendering.rs`, `locale_rendering.rs`, `rendering_receipt.rs`, `safe_escaping.rs`, `subject_rendering.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved templates and typed content
   ↓
Src Templates Rendering module boundary
   ↓
rendered recipient-scoped notification candidate
~~~

# Scalability

No semantic limit is imposed on eligible templates / rendering module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TemplateUnapproved`, `ArgumentInvalid`, `LocaleUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TemplateId`, `Edition`, `LocaleRef`, `InputSchema`, `ContentClassification`, `PayloadRef`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A template requiring an amount renders exact source value without changing it; a missing required argument blocks approval, and a private field excluded from the body is excluded from notifications and preview metadata. In a synthetic composition fixture, import each previously qualified child (`body_rendering.rs`, `channel_rendering.rs`, `conditional_rendering.rs`, `locale_rendering.rs`, `rendering_receipt.rs`, `safe_escaping.rs`, `subject_rendering.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
