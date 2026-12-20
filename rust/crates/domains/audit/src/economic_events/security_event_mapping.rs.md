<!-- Security Event Mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns the security event mapping contract within Audit `economic_events`. Planned target `src/economic_events/security_event_mapping.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 3246. The pinned owner design declares `src/economic_events/security_event_mapping.rs` at line 3246.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

History binds scoped subject identity, predecessor, sequence and owner receipt. Exact redelivery is idempotent. Timestamp, correlation tag or event checksum alone neither qualifies authorship nor proves history complete. Security event mapping keeps exact original input and maps only known qualified references; fail cutover on a lossy or ambiguous mapping.

# Integration

~~~text
durable source event owners
   ↓
Security Event Mapping
   ↓
authorized history and verifier
~~~

# Scalability

No semantic limit is imposed on eligible security event mapping inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `SequenceGap`, `ScopeMismatch`, `OutcomeUnknown`, `EventConflict`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `Scope`, `OriginalOperationId`, `EventId`, `Sequence`, `OwnerReceipt`, `SubjectRevision`, `PredecessorRef`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Read a fixed history of 501 events in pages and verify the final stored sequence independently. A replay of operation 501 returns its original event; with a known gap the report is incomplete. In the security event mapping projection verify: History binds scoped subject identity, predecessor, sequence and owner receipt. No owner state changes when inspecting the result.
