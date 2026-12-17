# Vimbai TRUST implementation handoff: cutover verification

This batch turns 15 proposed cutover gates into 30 deterministic cases. It does not approve an implementation, release, or replacement for original TRUST Revision 211. Existing coverage stays at 1,767 mapped files. Reuse the [file evidence register](BATCH-116-FILE-EVIDENCE-REGISTER.md); it is not a pass ledger. Pinned repository: `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`.

- [Detailed fixtures and expected owner observations](BATCH-117-CUTOVER-FIXTURES.md)
- [GitHub Actions and CI/CD evidence handoff](BATCH-117-CI-EVIDENCE.md)
- [Preservation audit and outstanding authority checks](BATCH-116-PRESERVATION-AUDIT.md)

## Fixture harness

1. Start each case in a fresh isolated namespace and scenario-specific transaction store. Use test-provided monotonic ticks and explicit barriers (prepare, pre-effect, durable effect, response, acknowledgement); never use elapsed sleeps for ordering. Identifiers A/B represent stable IDs, not display labels. Record time as ordered tick in tests and a typed timestamp plus clock domain where real time is relevant.
2. Authorize only stated fixture capabilities. Supply facts through their actual owner interfaces, independent of the component being verified. Freeze a candidate and comparison baseline. Capture well-formed reference state before the action, including association generation, event sequence and qualified acknowledgements where applicable.
3. Apply the exact case action at the named barrier, then interrogate the relevant owner independently. Snapshot reads must use the same watermarks as specified by the fixture. Count effect-level records, not just API status or transport attempts. Detect any unexpected mutation, excluding separately scoped permitted denial auditing.
4. Compare deterministic primary replies and effect evidence independently. When a required backend/provider, governing contract or target is unavailable, record Blocked with the exact missing prerequisite. A case that never started is NotRun; a case that ran and contradicted the predicate is Failed. If an action committed but the reply is lost, resolve via the original operation ID; never add another business operation solely because of the missing reply.
5. Run positive and negative cases on separate fresh state. Passing one does not satisfy the other. Re-run both on any candidate, policy, manifest, provider or platform change relevant to the claim. Never reuse evidence attached to different immutable inputs.

## Result receipt v1 (design, not an allocated wire API)

| Field | Requirement |
|---|---|
| Schema and case | `schema_version=1`; gate and case ID; run/attempt ID; evidence class = documentation or runtime; exactly one of NotRun, Blocked, Failed, Passed. |
| Candidate identity | Full repository commit, build artifact SHA-256 when applicable, contract/fixture digests and platform/target/profile. For deployed tests, record resolved runtime configuration, image digest, backend, and relevant policy/lock revisions. |
| Before/after cuts | Tenant/Book/entity opaque fixture IDs, writer/association generations, pre/post read barriers and sanitized delta; no tokens, KYC documents, keys or actual customer records in artifacts. |
| Expected/observed | Typed outcome, owner and affected record set, operation ID, count of durable effects, audit class and whether evidence is authoritative or simulated. Blocked/NotRun may not contain a positive observation. |
| Observation provenance | Producer, evidence references/digests and reviewers; distinguish business effects, scheduling, transport acknowledgement, and protected disclosure. Outputs from a simulation or the component alone cannot substitute for required independent owner readings. |
| Failure and retry | Record mismatch or missing prerequisite; distinguish safe repeat of an idempotent attempt, unknown outcome requiring original-receipt lookup, and no further attempt until an owner resolves the blocker. |

## Implementation and release order

Implement harness/reporting first with synthetic facts (no live effects), then Books and Identity migration checks in isolated fixtures, then Security and storage checks behind existing admission, then staging-only evidence collection. New protected capability stays unavailable until governing authorities and affected owners approve and target/profile cases pass. First-party Rust modules, tests, examples and tools must forbid unsafe code and retain adjacent contract documents. Use native scheduling/barriers; an async client response must not establish commit. No PR, workflow edits or deployment are part of this package.

## Supplied historical attachment

The [Revision 003 preservation comparison](BATCH-117-REV003-PRESERVATION.md) validates the supplied archive and traces 945 queued lines. It found 769 exact text matches in six bundled drafts and 176 exact lines in the expanded Domain Identity master held in pinned Git. Do not retire the expanded master or infer semantic equivalence from these counts. Revision 211 remains separate.
