# Regression specifications — 035

Not executed. Each scenario requires authoritative dependency fixtures and legacy compatibility checks.

- LE01 — **Account identity**: Rename an account with historical postings; identity and history remain stable.
- LE02 — **Atomic update**: Interrupt update; original or new revision survives, never missing account.
- LE03 — **Concurrent creation**: Two creates with same scoped identity yield one account.
- LE04 — **Role validation**: Create and update reject the same invalid purpose.
- LE05 — **Extensible purpose**: Register approved new purpose without consumer code changes.
- LE06 — **Multiple purpose holders**: Resolve by explicit dimension or return ambiguity.
- LE07 — **Deletion history**: Reference beyond record 2000 prevents destructive deletion.
- LE08 — **Complete chart**: Account 2001 remains discoverable.
- LE09 — **Complete journal**: Entry 4001 contributes to complete snapshot.
- LE10 — **Snapshot pagination**: Concurrent write does not change existing snapshot pages.
- LE11 — **Unknown consumer**: Authorized new consumer receives identical idempotency protection.
- LE12 — **Equivalent retry**: Same operation and intent resolves original receipt.
- LE13 — **Conflicting retry**: Same operation different intent refuses.
- LE14 — **Equal amounts**: Distinct decisions of equal amount both permitted.
- LE15 — **Unknown commit**: Timeout resolves via authoritative lookup, never blind repost.
- LE16 — **Receipt binding**: Mismatched receipt cannot mark accounting decision committed.
- LE17 — **Period race**: Closure between prepare and commit triggers precondition failure.
- LE18 — **Trusted context**: Caller timestamp or status cannot grant commitment.
- LE19 — **Multi-line**: Exact balanced multi-line intent uses canonical validation.
- LE20 — **Tax account**: Existing but incompatible account refuses.
- LE21 — **Tax ambiguity**: Multiple candidate accounts require explicit valid resolution.
- LE22 — **Tax base**: Approved unusual tax amount evaluated by policy, not universal ceiling.
