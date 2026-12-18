# Batch 086 existing design reconciliation

Prior content and past clarifications retained in full. These notes specify safe boundaries for the first implementation handoff, not code or confirmed runtime support.

| Master candidate | Area | Clarification |
|---|---|---|
| [.github/workflows/WORKFLOWS-DESIGN.md](../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md) | Compatibility and runtime qualification | Check canonical cross-client framing separately from real adapter and durable ledger tests. |
| [apps/flutter/FLUTTER-DESIGN.md](../apps/flutter/FLUTTER-DESIGN.md) | Exact protocol envelope | Pin exact framed wire format to frozen origin bytes and do not regenerate a pending sale from the view. |
| [rust/apps/api-server/API-SERVER-DESIGN.md](../rust/apps/api-server/API-SERVER-DESIGN.md) | Opt-in route and live authorization | Mount explicit opted-in draft-only route and keep all documented legacy journal aliases separate. |
| [rust/crates/adapters/database/DATABASE-DESIGN.md](../rust/crates/adapters/database/DATABASE-DESIGN.md) | Atomic inert receipt and replay | Guard unique inert admission and compatible rollback without conflating storage ACK with owner posting. |
| [rust/crates/domains/accounting/ACCOUNTING-DESIGN.md](../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) | Separate protected posting | Separate tender evidence, accounting mapping and independent posting command from accepted drafts. |
| [rust/crates/domains/reporting/REPORTING-DESIGN.md](../rust/crates/domains/reporting/REPORTING-DESIGN.md) | Compatibility and runtime qualification | Do not use DraftAccepted, HTTP status or numerical agreement as evidence of Posted. |
| [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md](../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) | Separate protected posting | Require exact durable journal receipt under the posting operation only, not a transport receipt. |
| [rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md](../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md) | Opt-in route and live authorization | Check current proof for exact origin Book, action, actor and device-generation scope on admission and lookup. |
| [rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md](../rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md) | Exact protocol envelope | Keep candidate admission inert and separate from any legacy tier mapping or completed sale. |
| [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md](../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) | Atomic inert receipt and replay | Commit draft and receipt atomically and resolve uncertain outcomes via original identity. |
