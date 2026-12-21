# Ownership

This file owns the channels module surface contract for Events `channels`. The planned target `src/channels/mod.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 900.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:900](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L900).

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Live socket receipt and UI observation do not prove domain application. Connection and stream authorization are refreshed; recipient scope, resume cursor and event identity survive deduplication. On overload defer or disconnect with explicit gap; no silent broadcast. Expose the eleven exact local channel child interfaces: `book_channel.rs`, `channel.rs`, `channel_authorisation.rs`, `channel_identity.rs`, `channel_lifecycle.rs`, `channel_membership.rs`, `channel_registry.rs`, `organisation_channel.rs`, `personal_channel.rs`, `private_channel.rs`, `service_channel.rs`. Preserve the seven separately owned topic descriptors as cross-boundary references, not channel imports: `../topics/topic.rs`, `../topics/topic_authorisation.rs`, `../topics/topic_lifecycle.rs`, `../topics/topic_namespace.rs`, `../topics/topic_pattern.rs`, `../topics/topic_registry.rs`, `../topics/topic_resolution.rs`. Import does not render, publish, transmit or grant access.

**File-specific invariant:** The original legacy topics-path archive at master line900 conflates the overall topic/channel catalogue inventory. Exact canonical channels facade has eleven direct children: channel.rs, channel_identity.rs, channel_registry.rs, book_channel.rs, organisation_channel.rs, personal_channel.rs, service_channel.rs, private_channel.rs, channel_membership.rs, channel_authorisation.rs, channel_lifecycle.rs. The seven separately declared topic child interfaces (topic, topic_registry, topic_namespace, topic_pattern, topic_resolution, topic_authorisation, topic_lifecycle) at lines890–897 are sibling topic-owner declarations, not imports or children of channels. Preserve their historical inventory as distinct cross-boundary description, not merged ownership. Qualification requires prior channels/channel_identity relocation and verified exact SHA; no duplicate topics-path channel facade. This inert catalogue separates opaque channel identity, profile class, membership observation and historical review reference from active authority, live sessions or actual delivery. Direct owner-local child contracts: `book_channel.rs.md`, `channel.rs.md`, `channel_authorisation.rs.md`, `channel_identity.rs.md`, `channel_lifecycle.rs.md`, `channel_membership.rs.md`, `channel_registry.rs.md`, `organisation_channel.rs.md`, `personal_channel.rs.md`, `private_channel.rs.md`, `service_channel.rs.md`.

# Integration

```text
authorized connection and qualified scoped stream
   ↓
channels module surface
   ↓
live client messages and bounded catch-up
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible channels module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeRevoked`, `CursorInvalid`, `QueueExhausted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SessionRef`, `Scope`, `SubscriptionRef`, `EventId`, `Cursor`, `QueueBudget`, `TransportOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [E](../../EVENTS-ACCEPTANCE-156.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Synthetic catalogue lists eleven canonical channel child descriptors and seven sibling topic declarations without duplicating ownership. C1 in namespace N1 and C1/N2 remain distinct opaque channel refs; unscoped reference ambiguous and no payload, protected names, connection, grant or message. No operation or actual access decision.

Original acceptance trace: `rust/crates/platform/events/EVENTS-ACCEPTANCE-156.md#e`. This is design qualification only; execution and owner acceptance remain NotRun.
