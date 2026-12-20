<!-- Templates / rendering receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns the rendering receipt contract for Notifications `templates/rendering`. The planned target `src/templates/rendering/rendering_receipt.rs` appears in the [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 967.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome. No protected effect is executed here.

# Invariants

Render only qualified values under pinned template and approved locale. Escape inserted text and do not execute embedded expressions. Accessibility output, exact attached values and sensitive display exclusions survive transformations. Keep rendering receipt pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt. This record only describes qualified local inbox or preference history. It does not send, queue, route or resume any message.

# Integration

~~~text
approved templates and typed content
   ↓
Templates / rendering receipt
   ↓
rendered recipient-scoped notification candidate
~~~

# Scalability

No semantic limit is imposed on eligible rendering receipt work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TemplateUnapproved`, `ArgumentInvalid`, `LocaleUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TemplateId`, `Edition`, `LocaleRef`, `InputSchema`, `ContentClassification`, `PayloadRef`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/templates/rendering/rendering_receipt.rs, use an isolated fixture for this contract: Keep rendering receipt pinned to authorized edition, recipient scope and original operation. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
