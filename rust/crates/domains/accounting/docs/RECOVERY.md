# Recovery

## Normative responsibility

Recover accounting decisions and pending intents without duplicate effects.

## Integration and behavior

Use runtime and persistence guarantees, durable correlation and ledger receipt lookup; never assume timeout means failure.

## Acceptance criteria

Inject crash before and after commitment and verify reconciliation.

## Implementation status

Proposed design; repository-wide interface verification and implementation remain pending.

## Controlling reconciliation — revision 106

Proposed allocation: `execution/outcome_resolution.rs; execution/recovery.rs` (existing proposed modules; no new infrastructure engine).

Persist correlation through established execution contracts. Distinguish not submitted, unknown, committed and authoritative rejection. Timeout is unknown; query original operation before retry. If receipt and register disagree, repair metadata from verified evidence without reposting.

Acceptance: Crash after durable commit returns original receipt; ambiguous legacy journal remains under review.
