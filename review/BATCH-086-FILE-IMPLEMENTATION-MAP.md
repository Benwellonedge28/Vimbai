# Batch 086 exact source and proposed files

See [handoff](BATCH-086-HUSTLE-ADMISSION-HANDOFF.md) and [source trace](BATCH-086-SOURCE-TRACE.md). API and ledger names below are exact only in the Existing section. New names are proposed placement; verify dependency direction and crate integration before creating files.

| Kind | Repo path or proposed path | Boundary |
|---|---|---|
| Existing | `rust/apps/api-server/src/lib.rs` | Mount optional candidate router only after opt-in capability, no edit to existing offline router semantics. |
| Existing | `rust/apps/api-server/src/offline_staging.rs` | Preserve old journal routes and aliases; no draft fallback. |
| Existing | `rust/crates/platform/offline-sync/src/sync.rs` | Preserve old SHARED Book tier/membership behavior; new product admission is explicit. |
| Existing | `rust/crates/domains/accounting/src/ledger_book.rs` | Verify journal and receipt boundaries separately; no draft writes call into this file. |
| Existing | `rust/crates/kernel/ledger-services/src/lib.rs` | Preserve Ledger Core authority; verify storage-backed receipt ownership before choosing the W3 port. |
| Proposed | `rust/crates/platform/offline-sync/src/hustle_draft/envelope.rs` | Canonical framed bytes and exact parser, with envelope.rs.md. |
| Proposed | `rust/crates/platform/offline-sync/src/hustle_draft/admission.rs` | Scope/epoch fence and atomic inert repository port, with admission.rs.md. |
| Proposed | `rust/crates/platform/offline-sync/src/hustle_draft/receipt.rs` | Admission receipt validation and authorized lookup, with receipt.rs.md. |
| Proposed | `rust/apps/api-server/src/hustle_draft_routes.rs` | Transport only; no Accounting dependency from handler, with hustle_draft_routes.rs.md. |
| Proposed W3 | `rust/crates/domains/accounting/src/hustle_posting_intent.rs` | Explicit tender and chart review and separate posting command, with hustle_posting_intent.rs.md. |
| Proposed W3 | `rust/crates/kernel/ledger-services/src/committed_receipt_lookup.rs` | Generic authorized durable receipt lookup, with committed_receipt_lookup.rs.md. No dependency on Hustle. |
| Proposed test | `rust/apps/api-server/tests/hustle_draft_admission_http.rs` | Capability disabled/enabled, exact bytes, scope revocation, replay and zero protected effects, companion .rs.md required. |

For W3, use a generic owner port and guard before proposing a real path; service package must remain consumer-independent. Do not model a second owner of journal state. API test doubles prove wiring only, not production authorization or durability.
