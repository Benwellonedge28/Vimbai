# integrity/proofs: portable proofs about a history

## As built, 2027-01-01

Inclusion and consistency proofs. Only their versioning is built: with no proof format approved, every proof is refused.

## The design

Design only. Every test is **NotRun**. Parent: [integrity](../mod.rs.md). Inclusion and consistency proofs are conditional on an
approved [Merkle profile](../merkle/mod.rs.md). Segment and completeness proofs need only the chain and a checkpoint.

## Purpose and scope

Let an outside party check a claim about a ledger from a file, offline. A proof shows only its own claim. None shows that an entry
was authorised or correctly accounted for.

## Files

| File | Claim checked | Needs first |
| --- | --- | --- |
| `mod.rs` | Declarations only | none |
| `proof_version.rs` | Select the format of a proof; refuse unknown ones | `foundation/versions.rs`, `integrity/algorithm_version.rs` |
| `history_segment.rs` | "These entries follow each other between these two ends" | `proof_version.rs`, `history/verification.rs` |
| `inclusion.rs` | "This entry is at this position in the tree with this root and size" | `proof_version.rs`, `merkle/verification.rs` |
| `consistency.rs` | "The larger tree only added entries to the smaller one". Binds both roots and both sizes | `proof_version.rs`, `merkle/verification.rs` |
| `completeness.rs` | "Nothing is missing between these ends". Needs a trusted checkpoint at the upper end | `history_segment.rs`, `checkpoints/trusted_reference.rs` |
| `verification.rs` | Dispatch to the right check and report what was and was not shown | `inclusion.rs`, `consistency.rs`, `completeness.rs` |

## Rules

- Proof files are untrusted input. Check version, declared sizes and budget before allocating or hashing.
- The result names the claim, scope, range, format, and the root or checkpoint relied on, with that item's trust state.
- `completeness.rs` returns `Incomplete` without a trusted checkpoint. An inclusion proof never upgrades to completeness (LC-029).
- A proof reveals commitments and positions. Whoever exports one must confirm the reader may know that the entries exist.

Errors: `UnsupportedFormat`, `Malformed`, `ScopeMismatch`, `ClaimNotShown`, `Incomplete`, `BudgetExhausted`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| PRF-01 | Valid inclusion proof used with the right root and wrong size | `ClaimNotShown` |
| PRF-02 | Segment proof with its last entry removed and the end left as stated | `ClaimNotShown` |
| PRF-03 | Completeness asked for with an untrusted checkpoint | `Incomplete` |
| PRF-04 | Larger tree that changed one early entry | consistency `ClaimNotShown` |
| PRF-05 | File claiming 2^60 path steps | refused before allocation |
| PRF-06 | Proof from another Book | `ScopeMismatch` |
| PRF-07 | Published RFC 6962 inclusion and consistency examples | match |
