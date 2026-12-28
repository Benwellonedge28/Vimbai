# Books: `src/books`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Opening, changing, copying and closing a Book. `platform/books` is designed and has no code; Books are created today by `platform/offline-sync/src/sync.rs`, and `POST /books` also installs the standard rules.

## Files

| File | What it does |
| --- | --- |
| `book_contract_binding.rs` | The calls this folder makes on Books, and the revision expected. |
| `creation/create_book.rs` | Open a Book: owner, currency, first accounts, settings and rules, as one act. |
| `creation/book_initialization.rs` | The parts of creation in order, so an interrupted one can be finished. |
| `creation/defaults_binding.rs` | The starting settings for the kind of Book, as data. |
| `creation/accounting_configuration_binding.rs` | Currency, calendar, standard and chart, through Accounting. |
| `creation/automation_installation_binding.rs` | Install the standard rules, through Automation Hands. |
| `lifecycle/activate_book.rs` | Ready for use. |
| `lifecycle/archive_book.rs` | Read-only from now on. |
| `lifecycle/restore_book.rs` | Back from archive. |
| `lifecycle/lifecycle_authorization.rs` | Who may do each of these. Usually only an owner. |
| `configuration/configuration_binding.rs` | Settings in force on a date. |
| `configuration/configuration_revision.rs` | Each change is a new revision. |
| `configuration/configuration_change.rs` | Change a setting, after showing what it affects. |
| `portability/book_import.rs` | Bring in a `.vbook` or `.vbooks` file as a new Book. |
| `portability/book_export.rs` | Write one. |
| `portability/backup_coordination.rs` | Take and check a `.vbackup`. |
| `portability/restoration_coordination.rs` | Restore into a new Book by default. |
| `portability/container_binding.rs` | The file formats, owned by Books. Nothing is parsed or encrypted here. |
| `access/book_authority_binding.rs` | What this person may do in this Book. |
| `access/book_entitlement_binding.rs` | What this Book's plan includes. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `book_operation_context.rs` | [`src/context/scope/book_scope.rs`](../context/mod.rs.md) |

## Rules

- A half-made Book is not shown as ready. Repeating creation finishes it and does not make a second one.
- The Book's currency cannot change after the first posting.
- Restoring over a Book in use needs its own confirmation, and keeps a copy of what it replaces.
- A Book leaves its organisation only by the rules of Tenancy (ADR-010).
- An imported Book's chain is verified before it opens. A broken one opens for reading only, with the reason.

## Errors

`BookIncomplete(missing)`, `CurrencyFixed`, `FileNotAuthentic`, `ChainBroken`, `BookArchived`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| BOK-01 | Crash after accounts, before rules; repeated | One Book with its rules |
| BOK-02 | Change currency after posting | `CurrencyFixed` |
| BOK-03 | One byte of a `.vbook` changed | `FileNotAuthentic`; nothing created |
| BOK-04 | Post into an archived Book | `BookArchived` |
| BOK-05 | New kind of Book added as data | No Rust changes |
