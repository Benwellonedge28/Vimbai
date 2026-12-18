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
