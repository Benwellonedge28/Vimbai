# Keep unavailable source recoverable

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-047-PORTABLE-BOOK-HANDOFF.md) · [Source trace](../../BATCH-047-SOURCE-TRACE.md).

**Scope and design owners:** [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [RECEIVABLES-DESIGN.md](../../../rust/crates/domains/receivables/RECEIVABLES-DESIGN.md) · [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md)

**Typed input / prestate:** Target archive verified, source phone lost, owner unknown result

**Decision / exact output:** Staged read-only plus recoverability status

**Qualification and no-effect condition:** No active target until authoritative activation; no automatic source deletion

**Legacy compatibility:** Historical archive stays valid for exact cut

## Acceptance cases

### B047-close-keep-unavailable-source-recoverable-01: operation-control

Use exact specified input and inspect result, no-effect rule and compatibility with independent owner readback.

### B047-close-keep-unavailable-source-recoverable-02: old-profile

Load a supported historical profile with equivalent facts. Verify its compatibility promise or explicit unqualification while keeping retained IDs and bytes.

### B047-close-keep-unavailable-source-recoverable-03: lost-boundary

Stop before operation publication, separately after possible durable publication but before response, then examine saved stage or original receipt. No automatic promotion or repeated effect from ambiguous transport.

### B047-close-keep-unavailable-source-recoverable-04: coverage-gap

Withhold the decisive section, typed identity or owner witness while preserving other facts and counts when possible. Report the actual gap and block false completeness.

### B047-close-keep-unavailable-source-recoverable-05: scope-change

Substitute a valid but different Book, target device, legal entity, purpose or audience in the operation’s authority context. Do not borrow the original activation, disclosure or effect.

### B047-close-keep-unavailable-source-recoverable-06: post-cut

Move the decisive observation, revision or provisional data after the sealed cut and preserve original bytes. Only an eligible later linked action can include it.

### B047-close-keep-unavailable-source-recoverable-07: stale-incumbent

Advance the current admission, supported policy or writer generation before acting. Cannot promote or mutate using stale proof; a historical read remains tied to its cut.

### B047-close-keep-unavailable-source-recoverable-08: same-ID-different-content

Supply the same reference or semantic identity with a non-equivalent value or bytes. For writes reject or leave unresolved per owner; for reads do not conflate values or silently replace original retained evidence.

### B047-close-keep-unavailable-source-recoverable-09: independent-restore-readback

At the applicable stage restart from isolated stored inputs and independently check original outcome, exact data and forbidden side effects. Missing executable witness remains Blocked rather than success from labels.
