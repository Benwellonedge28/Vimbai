# Batch 087 existing design reconciliation

Prior content and past clarifications retained in full. These notes specify safe boundaries for the first implementation handoff, not code or confirmed runtime support.

| Master candidate | Area | Clarification |
|---|---|---|
| [.github/workflows/WORKFLOWS-DESIGN.md](../.github/workflows/WORKFLOWS-DESIGN.md) | Qualification and capability switches | Qualify immutable client and server artifacts on exact executed storage and restart evidence. |
| [apps/flutter/FLUTTER-DESIGN.md](../apps/flutter/FLUTTER-DESIGN.md) | Expand and preserve | Preserve exact local operation identities and frozen drafts across local schema upgrades and device restart. |
| [rust/apps/api-server/API-SERVER-DESIGN.md](../rust/apps/api-server/API-SERVER-DESIGN.md) | Compatible rollback and roll-forward | Hold new writers and restore only proven compatible routes while preserving durable effects. |
| [rust/crates/adapters/database/DATABASE-DESIGN.md](../rust/crates/adapters/database/DATABASE-DESIGN.md) | Expand and preserve | Keep migration expansion explicit, compatibility evidenced, and managed application Verify-only. |
| [rust/crates/domains/data/DATA-DESIGN.md](../rust/crates/domains/data/DATA-DESIGN.md) | Verified isolated restore | Use real archive-byte digest and disposable restore witness rather than completed metadata. |
| [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md](../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) | Receipt lineage and cuts | Independent posting evidence remains separate from admission or restore; never rewind history. |
| [rust/crates/platform/books/BOOKS-DESIGN.md](../rust/crates/platform/books/BOOKS-DESIGN.md) | Verified isolated restore | Restore data inert until current custody and separately authorized activation qualify. |
| [rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md](../rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md) | Qualification and capability switches | Roll out local capture, inert peer and future protected posting under separate gates. |
| [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md](../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) | Receipt lineage and cuts | Preserve immutable admission receipt lineage and original scope through restore and resume. |
| [rust/crates/runtime/RUNTIME-DESIGN.md](../rust/crates/platform/runtime/RUNTIME-DESIGN.md) | Compatible rollback and roll-forward | Order writer fencing and original-ID resolution before fallback or roll-forward. |
