# Operation registry: `src/registry`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

The one list of what this application can do. Clients, automation, workflows and the API all read the same list, so none can offer something the others cannot run.

## Files

| File | What it does |
| --- | --- |
| `operation_registry.rs` | `OperationRegistry`: every descriptor and handler. Read-only once built. |
| `command_registry.rs` | View of the registry limited to commands. |
| `query_registry.rs` | View limited to queries. |
| `capability_registry.rs` | Which owners' capabilities are present in this build, and at which revision. |
| `registration.rs` | The builder. Each use-case folder has one `register(&mut builder)` function; `lib.rs` calls them in a fixed order. |
| `resolution.rs` | Finds the handler for a reference. An exact revision, or the newest compatible one when the caller allows it. |
| `registry_snapshot.rs` | An ordered, hashable listing, recorded with long-running work so a resumed operation can tell whether its handler changed. |
| `registry_validation.rs` | Refuses duplicates, unknown capabilities, and descriptors that contradict themselves. |
| `metadata/operation_metadata.rs` | Name, revision, plain-language title and description, owner. |
| `metadata/scope_requirements.rs` | Whether the operation needs a Book, an organisation, several Books, or none. |
| `metadata/authority_requirements.rs` | The permission asked of Security, and whether approval or step-up may be demanded. |
| `metadata/execution_requirements.rs` | Interactive or background, time and memory budget, whether it may run offline. |
| `metadata/financial_effect.rs` | `None`, `ProposesPosting` or `Posts`. Decides whether commitment evidence is required for completion. |
| `compatibility/operation_alias.rs` | An old name that resolves to a current operation, for clients already in use. |
| `compatibility/revision_resolution.rs` | Which revisions are compatible with which. |
| `compatibility/deprecated_operation.rs` | Still runs, and says what replaces it and since when. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Two registrations with the same name and revision stop start-up. The later one never wins quietly.
- An operation whose capability is `NotBuilt` is listed as unavailable with the reason. It is not hidden, and it is not runnable.
- An operation marked `Posts` cannot be registered without a recovery contract.
- The calculators in `apps/api-server/src/lib.rs` already share one table between the list and the runner. That property must survive the move into `src/calculations/calculator_registry.rs`.

## Errors

`DuplicateOperation`, `UnknownOperation`, `CapabilityUnavailable`, `RevisionNotSupported`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| REG-01 | Two folders register `invoice.issue@1` | `DuplicateOperation` at start-up, naming both |
| REG-02 | Caller asks for a revision that was never published | `RevisionNotSupported`, listing those that are |
| REG-03 | Old alias used | Current handler runs; outcome names the current operation |
| REG-04 | Registration order changed | Identical snapshot |
| REG-05 | `Posts` operation with no recovery contract | Start-up refused |
