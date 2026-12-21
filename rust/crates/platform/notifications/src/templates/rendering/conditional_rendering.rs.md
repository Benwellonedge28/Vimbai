<!-- Templates / conditional rendering; planned design only, no implementation claimed. -->

# Ownership

This file owns the conditional rendering contract for Notifications `templates/rendering`. The planned target `src/templates/rendering/conditional_rendering.rs` appears in the [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 965.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome. No protected effect is executed here.

# Invariants

Render only qualified values under pinned template and approved locale. Escape inserted text and do not execute embedded expressions. Accessibility output, exact attached values and sensitive display exclusions survive transformations. The conditional rendering carries its output or mapping edition and source values. Rendering never rewrites exact amounts, independent evidence or control status. This record only describes qualified local inbox or preference history. It does not send, queue, route or resume any message.

# Integration

~~~text
approved templates and typed content
   ↓
Templates / conditional rendering
   ↓
rendered recipient-scoped notification candidate
~~~

# Scalability

No semantic limit is imposed on eligible conditional rendering work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TemplateUnapproved`, `ArgumentInvalid`, `LocaleUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TemplateId`, `Edition`, `LocaleRef`, `InputSchema`, `ContentClassification`, `PayloadRef`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/templates/rendering/conditional_rendering.rs, use an isolated fixture for this contract: The conditional rendering carries its output or mapping edition and source values. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
