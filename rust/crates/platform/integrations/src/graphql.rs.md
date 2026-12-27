# graphql.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| An amount written in a query keeps every digit, and `convert_currency` sends amounts back as text | `a_long_amount_is_converted_to_the_last_digit` |
| The rates are the Book's own. A pair without one is null, and converting it is refused. Until 2026-12-26 six fixed rates were used, and 1 for any other pair | `a_rate_is_answered_where_one_is_known_and_nowhere_else`, `a_conversion_uses_the_books_rate_and_refuses_a_pair_without_one` |
| Rows are the Book's, with the fields and filters that were asked for | `a_query_answers_the_books_rows_with_the_fields_and_filters_it_asks_for` |
| A field or an argument that does not exist is refused by name | `what_is_outside_the_schema_is_refused_by_name` |
| A change is made once or refused, and never only said. A journal entry without a status is a draft, and the answer says so | `a_change_is_made_once_or_refused_and_never_only_said` |
| A query may go 16 levels deep and ask for 20 fields at once. A deep one used to be able to stop the engine | `a_query_that_goes_too_deep_or_asks_too_much_is_refused` |
| Letters outside plain English, a dollar sign and a backslash in a text arrive as they were written | `text_comes_through_as_it_was_written` |
| An empty Book answers nothing made up | `an_empty_book_answers_nothing_made_up` in `rust/apps/api-server/tests/graphql_http.rs` |
| What is changed here is what is read here, to the last digit | `what_is_changed_here_is_what_is_read_here` in the same file |

A rate is text with every digit it has, since 2026-12-27; it was a JSON number, which keeps about sixteen.

Every field is one or more requests to the engine's own addresses, made as the caller, so the checks of those addresses hold here. Until 2026-12-27 the door answered
sample rows, passed over its filters, and said a change had succeeded without making it. How the requests are carried is on
[graphql_door.rs](../../../../apps/api-server/src/graphql_door.rs.md).

An account comes from the chart and its balance from the trial balance; a transaction is a line of a bank feed; a budget's spending comes from the ledger; a
statement is worked out when it is asked for and has no id. A figure no record holds, such as a fraud score, is null. `create_transaction` is refused,
because no part of the engine keeps the kind of record it described.

**Contract:** TRUST6-124 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/src/graphql.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind recognized operation and exact selection/arguments to authorized owner; return only owner-observed values.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AdapterOperationUnsupported cannot emit canned success. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-124-A1

Unknown currency pair has no quoted rate, and no missing owner receipt is called committed. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Classify sample results and exact validation without effects

[Review scope](../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `576487b840a52e5916ffa0bc81c1fade6450eb32`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Integrations GraphQL facade and external owner receipts

**Typed input and preconditions:** Pinned static samples, legacy ignored filters and fallback numerical quote; typed QueryRevision, shape, provider capability and quote provenance..

**Required result:** Legacy preview labeled sample; new qualified operation uses independent supported connector and owner proof. Unknown pair returns UnsupportedPair.

**Failure/no-effect boundary:** No claims of record writes, sourced quotes or live provider completeness from facade values.

**Acceptance cases (NotRun):**

- B112-14-A: Changing legacy filters may retain sample, but identified as LegacySample.
- B112-14-B: Unknown qualified currency pair yields no conversion or mutation.


## Qualified GraphQL fields and owner confirmation

### Ownership

This file owns field-level schema, scoped validation and qualification of projected results.

### Does not own

This file does not own modeling Ledger effects or invoking providers without operator intent and authority.

### Invariants

Legacy graphql_request parses and projects built-in responses. Qualified field dispatch requires an approved contract edition, the exact root operation and scoped field authorization. A successful local GraphQL shape or HTTP status cannot certify owner effects. Mixed-field errors preserve authorized siblings and must not expose denied field IDs or synthetic fixture values as live facts.

### Integration

~~~text
Approved schema/operation and qualified owner adapter response
   ↓
Qualified GraphQL fields and owner confirmation
   ↓
Integration callers and conformance tests
~~~

### Scalability

Use variable schema validation and per-query resource limits; paginate approved result sets without silent truncation.

### Determinism

Pin normalized approved operation and variables, schema edition, owner receipt and applicable scope.

### Resource safety

Use safe Rust and never dispatch unknown operations; mask protected field existence from unauthorised callers.

### Errors

SchemaEditionUnsupported, OwnerNotConfirmed, FieldScopeDenied.

### Serialization

Schema and operation revision, typed field path/error category plus qualified receipt references where available.

### Testing

**Proposed; NotRun.** Canned journal-created success with no Ledger Services receipt returns unverified, not posted. An allowed sibling still renders, while a denied field reveals no record identity.
