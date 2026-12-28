# Application context: `src/context`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Who is asking, for which Book, on what evidence, and about which moment. Built once when an operation is accepted, then passed down unchanged.

## Files

| File | What it does |
| --- | --- |
| `application_context.rs` | The host's own facts: deployment, clock, capabilities available. |
| `operation_context.rs` | `OperationContext`: `OperationId`, verified scope, authority, effective time, correlation. The one type use cases receive. |
| `execution_context.rs` | Attempt number, deadline and cancellation signal for one attempt. Not stored with the outcome, because a retry has different ones. |
| `request_context.rs` | What the client sent before any of it was checked. Only `propagation/context_builder.rs` may read it. |
| `authority_context.rs` | The security decision and its obligations, by reference. Holds no roles and no policy text. |
| `correlation_context.rs` | Correlation and causation from `foundation`, as carried by a request. |
| `scope/user_scope.rs` | The authenticated person or service. |
| `scope/organisation_scope.rs` | The organisation, when the operation concerns one (ADR-010). |
| `scope/book_scope.rs` | The Book. Converts to `vimbai_store::BookScope` at the store and nowhere else. |
| `scope/deployment_scope.rs` | Which installation this is, for federation. |
| `scope/verified_scope.rs` | `VerifiedScope`: the three scopes above after Tenancy confirmed they belong together. Its constructor is private to `tenancy/scope_validation.rs`. |
| `temporal/effective_time.rs` | The date the act counts from in the accounts. |
| `temporal/recorded_time.rs` | When Vimbai accepted it. Set from the clock, never by a caller. |
| `temporal/scheduled_time.rs` | When a rule said it was due. |
| `temporal/execution_time.rs` | When this attempt ran. |
| `temporal/calendar_binding.rs` | Asks the Book's calendar which period an effective date falls in. |
| `evidence/authority_evidence.rs` | Reference to the security decision, with its policy revision and expiry. |
| `evidence/configuration_evidence.rs` | Which revision of the Book's settings was read. |
| `evidence/policy_revision.rs` | Name and revision of any policy the operation relied on. |
| `evidence/evidence_validation.rs` | Refuses evidence that is missing, expired, or about a different person, Book or operation. |
| `propagation/context_builder.rs` | Turns a `RequestContext` into an `OperationContext`, or refuses. The only way to make one. |
| `propagation/context_validation.rs` | Checks the finished context is complete for what the operation's descriptor demands. |
| `propagation/child_context.rs` | Context for a step inside an operation: same scope and authority, new causation. |
| `propagation/restricted_context.rs` | A child context with less: read-only, one Book out of several, or an earlier deadline. It can only narrow. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `evidence/identity_evidence.rs` | [`src/identity/identity_evidence.rs`](../identity/mod.rs.md) |

## Rules

- A user id, role or Book id in a request is a claim. It becomes scope only after Identity and Tenancy confirm it.
- The four times are four types. None converts silently into another. A depreciation charge for November that runs on 1 December has an effective time in November and an execution time in December.
- A child context never has more authority, a wider scope or a later deadline than its parent.
- Refusals for "no such Book" and "not your Book" read the same, so a caller cannot find out which Books exist.

## Errors

`ScopeNotVerified`, `EvidenceMissing`, `EvidenceExpired`, `EvidenceMismatch`, `ContextIncomplete`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| CTX-01 | Request names a Book the person does not belong to | Same refusal as a Book that does not exist |
| CTX-02 | Decision made for Book A, operation on Book B | `EvidenceMismatch` |
| CTX-03 | Child asks for a deadline after its parent's | Parent's deadline kept |
| CTX-04 | Request supplies a recorded time | Ignored; the clock's is used |
| CTX-05 | Retry after the authority expired | `EvidenceExpired`; no step runs |
