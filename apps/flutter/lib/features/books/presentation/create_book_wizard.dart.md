# File companion: create_book_wizard.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The step that names the Book also shows the money it keeps, US dollars until another is chosen.

| Rule | Where it is tested |
| --- | --- |
| Only currencies in use are offered for a new Book | `test/features/books/create_book_money_test.dart` |
| When the list cannot be read the page says so and still shows dollars | same file |

**Exact source:** [apps/flutter/lib/features/books/presentation/create_book_wizard.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/presentation/create_book_wizard.dart)

**Git blob:** `25310f81e0819f389feaaed76a16219bd2020465` · 12057 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Separate Book creation from placement

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `25310f81e0819f389feaaed76a16219bd2020465`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Books and Tenancy own separate results

**Typed input and preconditions:** CreateOpId, BookProfile and optional folder/org placement; wizard invokes createBook before separate placement.

**Required result:** Render creation only from receipt and optional placement as independent operation

**Failure/no-effect boundary:** Offline fresh create does not invent authoritative Book, key or selection

**Acceptance cases (NotRun):**

- B107-12-A: Created Book remains valid after declining organization placement
- B107-12-B: Unreachable engine before creation shows typed offline failure without local server Book


## Keep explicit Community creation distinct from Group compatibility

### Ownership

This file owns selected creation option and pending submission state.

### Does not own

This file does not own persisted classification, membership transfer or conversion of existing Books.

### Invariants

Legacy Group and nonprofit identifiers stay intact. Explicit Community creates a Community candidate without editing or relabeling an existing Group.

### Integration

~~~text
profile catalog and user choice
   ↓
Book creation wizard
   ↓
create Book command consumer
~~~

### Scalability

Page or group catalog entries without inferring aliases from display labels or imposing a profile count cap.

### Determinism

Bind selection to stable catalog ID and revision; translated labels cannot change the payload.

### Resource safety

Prevent duplicate in-flight submission and retain original operation identity for outcome lookup.

### Errors

An unsupported or withdrawn option stays unsubmitted; a lost response is pending lookup, not success.

### Serialization

Send explicit profile identity under the qualified request version and retain tier strings only in the legacy path.

### Testing

Proposed; NotRun. With an existing Group containing members and history, choose Community. Observe only a new Community create command; the Group ID, profile and existing members remain unchanged.

Provenance: pinned owner source, line 25; original design case `rust/crates/platform/books/PROFILE-ACCEPTANCE.md#BK73-03`.
