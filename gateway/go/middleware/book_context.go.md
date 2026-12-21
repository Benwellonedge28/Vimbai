# File companion: gateway/go/middleware/book_context.go

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/gateway/go/middleware/book_context.go). [Gateway design](../GO-GATEWAY-DESIGN.md).


## Batch 109 readiness rider: Tie Book context to one verified actor and Book

[Review scope](../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `ede0effe5303bffeebf288ef91bbe78631624dfc`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Tenancy supplies current membership; gateway qualifies context

**Typed input and preconditions:** Pinned distinguishes user-only absence, actor+Book cache, membership refusal and upstream unavailability..

**Required result:** Maintain legacy eligible read-cache behavior while protected commits need scoped current owner evidence. No fallback when selected Book fails.

**Failure/no-effect boundary:** Do not borrow other Book cached role or claim access based on config profile.

**Acceptance cases (NotRun):**

- B109-19-A: Eligible B1 fixture receives B1 membership context.
- B109-19-B: B2 membership store unavailable remains Unavailable and cannot use B1 context.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [gateway/go/middleware/book_context.go:76](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/gateway/go/middleware/book_context.go#L76).

Observed source: The pinned middleware has an explicit Book context boundary and comments requiring active membership evidence from the Book owner.

Required boundary: A shared Book descriptor without qualified current membership cannot become authorized Book context. Personal user-scoped requests remain distinct; an incomplete membership result is not a permission. The gateway must not create the Book membership itself.

**File-specific proposed acceptance (NotRun):** Isolated fixture has an ordinary user-scoped request and a separate fictional Book-context request whose supplied membership result is unknown. Preserve the former scope and report the latter context as unqualified, with no protected downstream effect. NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`gateway/go/middleware/book_context.go`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/book_context.go). Start at the pinned review anchor **type bookRole**, line 27; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority.

## Invariants

Revision 51 source observation at 2187ba166dcc (blob ede0effe5303bffeebf288ef91bbe78631624dfc): Client supplies Book ID and middleware verifies active membership; unscoped requests pass compatibility path.

Proposed readiness behavior: Bind cached check to current authority revision, do not allow fallback for protected operations, and verify again at sensitive effect boundary.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

## Integration

```text
provider input or owner evidence
   ↓
gateway/go/middleware/book_context.go
   ↓
qualified view or downstream adapter
```

## Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

## Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Keep versioned provider fields, stable IDs and exact types. A placeholder or transport envelope is not a durable owner receipt.

## Testing

Proposed acceptance IDs GW02, GW03, GW07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0401 · gateway/go/middleware/book_context.go

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/book_context.go) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/book_context.go.md)

Source Git blob: ede0effe5303bffeebf288ef91bbe78631624dfc. Companion SHA-256: dd8eaac785f5a6c7550fdfebec7556805e207587cc55656fcd929db20fde797c.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/go.mod): application/module review. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [type bookRole, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/book_context.go#L27)
- [type bookContextCache, L32](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/book_context.go#L32)
- [type bookRoleEntry, L37](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/book_context.go#L37)

Conventional test candidates, not confirmed coverage: [book_context_test.go](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/book_context_test.go).

#### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
