<!-- Templates / template approval; planned design only, no implementation claimed. -->

# Ownership

This file owns the template approval contract for Notifications `templates/governance`. The planned target `src/templates/governance/template_approval.rs` appears in the [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 972.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome. No protected effect is executed here.

# Invariants

Render only qualified values under pinned template and approved locale. Escape inserted text and do not execute embedded expressions. Accessibility output, exact attached values and sensitive display exclusions survive transformations. Qualify template approval against current authority for the exact audience and artifact edition. A stale grant or review cannot authorize a new effect. This record only describes qualified local inbox or preference history. It does not send, queue, route or resume any message.

# Integration

~~~text
approved templates and typed content
   ↓
Templates / template approval
   ↓
rendered recipient-scoped notification candidate
~~~

# Scalability

No semantic limit is imposed on eligible template approval work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TemplateUnapproved`, `ArgumentInvalid`, `LocaleUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TemplateId`, `Edition`, `LocaleRef`, `InputSchema`, `ContentClassification`, `PayloadRef`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/templates/governance/template_approval.rs, use an isolated fixture for this contract: Qualify template approval against current authority for the exact audience and artifact edition. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
