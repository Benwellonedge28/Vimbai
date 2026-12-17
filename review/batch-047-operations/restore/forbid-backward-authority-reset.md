# Forbid backward authority reset

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-047-PORTABLE-BOOK-HANDOFF.md) · [Source trace](../../BATCH-047-SOURCE-TRACE.md).

**Scope and design owners:** [WORKFLOWS-DESIGN.md](../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md) · [WORKFLOW-DESIGN.md](../../../rust/crates/domains/workflow/WORKFLOW-DESIGN.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md)

**Typed input / prestate:** Authoritative g8 active, g7 snapshot available, rollback request

**Decision / exact output:** Reject g7 writer restoration

**Qualification and no-effect condition:** Owner generation cannot decrease or admit stale device

**Legacy compatibility:** Prior g7 image remains an isolated historical reader if supported

## Acceptance cases

### B047-restore-forbid-backward-authority-reset-01: operation-control

Use exact specified input and inspect result, no-effect rule and compatibility with independent owner readback.

### B047-restore-forbid-backward-authority-reset-02: old-profile

Load a supported historical profile with equivalent facts. Verify its compatibility promise or explicit unqualification while keeping retained IDs and bytes.

### B047-restore-forbid-backward-authority-reset-03: lost-boundary

Stop before operation publication, separately after possible durable publication but before response, then examine saved stage or original receipt. No automatic promotion or repeated effect from ambiguous transport.

### B047-restore-forbid-backward-authority-reset-04: coverage-gap

Withhold the decisive section, typed identity or owner witness while preserving other facts and counts when possible. Report the actual gap and block false completeness.

### B047-restore-forbid-backward-authority-reset-05: scope-change

Substitute a valid but different Book, target device, legal entity, purpose or audience in the operation’s authority context. Do not borrow the original activation, disclosure or effect.

### B047-restore-forbid-backward-authority-reset-06: post-cut

Move the decisive observation, revision or provisional data after the sealed cut and preserve original bytes. Only an eligible later linked action can include it.

### B047-restore-forbid-backward-authority-reset-07: stale-incumbent

Advance the current admission, supported policy or writer generation before acting. Cannot promote or mutate using stale proof; a historical read remains tied to its cut.

### B047-restore-forbid-backward-authority-reset-08: same-ID-different-content

Supply the same reference or semantic identity with a non-equivalent value or bytes. For writes reject or leave unresolved per owner; for reads do not conflate values or silently replace original retained evidence.

### B047-restore-forbid-backward-authority-reset-09: independent-restore-readback

At the applicable stage restart from isolated stored inputs and independently check original outcome, exact data and forbidden side effects. Missing executable witness remains Blocked rather than success from labels.
