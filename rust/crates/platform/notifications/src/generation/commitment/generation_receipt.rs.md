<!-- Generation Receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns the generation receipt contract for Notifications `generation/commitment`. The pinned owner design declares `src/generation/commitment/generation_receipt.rs` at line 641.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Separate source event, content render, permission, durable delivery intent and requested dispatch. Require individualized delivery state for fanout and recheck scope on offline resume. Candidate text and simulations cannot send communications. Keep generation receipt pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

# Integration

~~~text
approved outgoing communication description
   ↓
Generation Receipt
   ↓
authorized notification candidate and deferred handoff
~~~

# Scalability

No semantic limit is imposed on eligible generation receipt work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InputIncomplete`, `SourceScopeMismatch`, `AuthorityRevoked`, `IntentUncommitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `PayloadEdition`, `OriginRef`, `IntentId`, `Scope`, `ChannelPlan`, `RecipientRef`, `ApprovalReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Fanout names three users; after qualifying all, one revocation before actual effect leaves two eligible and one blocked. Do not infer any delivery from generation. In the generation receipt projection, assert the precise module-specific invariant above and that no owner state is mutated by inspecting this result.
