# Batch 093 existing design reconciliation

Prior content and past clarifications retained in full. These notes specify safe boundaries for the first implementation handoff, not code or confirmed runtime support.

| Master candidate | Area | Clarification |
|---|---|---|
| [apps/flutter/FLUTTER-DESIGN.md](../apps/flutter/FLUTTER-DESIGN.md) | Compatibility and transition fencing | Present profile change separately from directory moves, Company creation and independently authorized archive reads. |
| [rust/crates/domains/accounting/ACCOUNTING-DESIGN.md](../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) | Separate Company boundary | New Company Book does not recognize legacy debt, assets or opening balances without separate qualified owner effects. |
| [rust/crates/domains/audit/AUDIT-DESIGN.md](../rust/crates/domains/audit/AUDIT-DESIGN.md) | Compatibility and transition fencing | Record before/after immutable revisions and hold invalid state without rewriting committed history. |
| [rust/crates/domains/data/DATA-DESIGN.md](../rust/crates/domains/data/DATA-DESIGN.md) | Scoped history and restoration | Preserve original bytes, receipts, historical profile and isolated readback on restore. |
| [rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md](../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md) | Separate Company boundary | A shared human controller does not grant both scopes or inherit Company privileges. |
| [rust/crates/platform/books/BOOKS-DESIGN.md](../rust/crates/platform/books/BOOKS-DESIGN.md) | Subject and choice verification | Separate effective profile revision for the same verified subject and new Company Book onboarding for a distinct subject. |
| [rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md](../rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md) | Subject and choice verification | Growth remains optional; no revenue or subscription threshold silently changes profile or owner. |
| [rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md](../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) | Scoped history and restoration | Only purpose-authorized scoped lineage, never automatic cross-Book archive or attachments. |
| [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md](../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) | Same-Book profile revision | Resolve pending original operations under their own Book/profile evidence, never retag them onto a Company Book. |
| [rust/crates/platform/tenancy/TENANCY-DESIGN.md](../rust/crates/platform/tenancy/TENANCY-DESIGN.md) | Same-Book profile revision | Same verified owning subject and Book required for profile-only change; directory association is not entity ownership. |
