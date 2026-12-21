<!-- Src Trail Capture interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `authoritative_event.rs`, `capture_contract.rs`, `capture_policy.rs`, `capture_receipt.rs`, `event_deduplication.rs`, `external_event.rs`, `unverified_assertion.rs`. The pinned owner design declares `src/trail/capture/mod.rs` at line 1445.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

History binds scoped subject identity, predecessor, sequence and owner receipt. Exact redelivery is idempotent. Timestamp, correlation tag or event checksum alone neither qualifies authorship nor proves history complete. Expose only the mapped child interfaces from this root: `authoritative_event.rs`, `capture_contract.rs`, `capture_policy.rs`, `capture_receipt.rs`, `event_deduplication.rs`, `external_event.rs`, `unverified_assertion.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `authoritative_event.rs`, `capture_contract.rs`, `capture_policy.rs`, `capture_receipt.rs`, `event_deduplication.rs`, `external_event.rs`, `unverified_assertion.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
durable source event owners
   ↓
Src Trail Capture interface composition
   ↓
authorized history and verifier
~~~

# Scalability

No semantic limit is imposed on eligible trail / capture module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `SequenceGap`, `ScopeMismatch`, `OutcomeUnknown`, `EventConflict`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `Scope`, `OriginalOperationId`, `EventId`, `Sequence`, `OwnerReceipt`, `SubjectRevision`, `PredecessorRef`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Read a fixed history of 501 events in pages and verify the final stored sequence independently. A replay of operation 501 returns its original event; with a known gap the report is incomplete. For this module, compare closure over `authoritative_event.rs`, `capture_contract.rs`, `capture_policy.rs`, `capture_receipt.rs`, `event_deduplication.rs`, `external_event.rs`, `unverified_assertion.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
