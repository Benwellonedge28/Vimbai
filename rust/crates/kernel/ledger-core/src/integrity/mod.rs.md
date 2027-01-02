## As built, 2027-01-01

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Built: `digest.rs` (a SHA-256 digest from Common with its purpose), `genesis.rs` (a format 1 history starts from a commitment to its Book, so two Books start differently) and `hash_chains/` with `entry_commitment.rs` (`commit_entry`) and `verification.rs` (`verify_chain`: each entry re-encoded from its facts must give its stored digest, name the one before it and follow it by one). Tested in `a_changed_entry_breaks_the_chain_where_it_changed` in `src/tests.rs`, `a_changed_entry_is_caught_where_it_changed` in `rust/tests/financial-integrity/tests/posting_door.rs`, and twenty thousand entries in `rust/tests/scale/tests/long_chain.rs`. `hash_chains/stored_journal.rs` stamps the journal as Accounting stores it under format 1, and has a page of its own. Not built: checkpoints, Merkle and privacy proofs, fork reports, and the legacy chain's move out of `src/hash_chain.rs`.

# integrity: commitments, history and hash chains

Design only. No Rust file exists here yet and every test below is **NotRun**. This page specifies the root of `src/integrity/`
and its `history/` and `hash_chains/` modules. Four parts have their own pages: [merkle](merkle/mod.rs.md),
[checkpoints](checkpoints/mod.rs.md), [proofs](proofs/mod.rs.md) and [privacy_proofs](privacy_proofs/mod.rs.md). It carries section
22 of [LEDGER-DESIGN.md](../../LEDGER-DESIGN.md).

## Purpose and scope

Make any later change to a posted entry detectable. Given canonical bytes, this module computes a commitment, links it to the one
before, and checks a supplied history. It reads no database, holds no keys, and posts nothing.

Common owns the SHA-256 function. Security owns keys and decides whom to trust. Database makes the link atomic. Ledger Services
fetches the history to be checked.

## Files

| File | Responsibility | Needs first |
| --- | --- | --- |
| `mod.rs` | Declare the modules and re-export reviewed types. No logic | none |
| `algorithm_reference.rs` | Name an approved digest algorithm. Today only SHA-256 | `foundation/identifiers.rs` |
| `algorithm_version.rs` | Bind the algorithm's revision. Refuse one that is older than the history already uses (LC-027) | `algorithm_reference.rs`, `foundation/versions.rs` |
| `digest.rs` | A digest with its algorithm. Digests of different algorithms never compare equal. Calls Common's SHA-256 | `algorithm_version.rs` |
| `contract.rs` | What a commitment claims, and the result type shared by every check here | `digest.rs`, `canonicalisation/domain_separation.rs` |
| `commitment.rs` | The only function that turns `CanonicalBytes` into a commitment | `contract.rs`, `canonicalisation/encoding.rs` |
| `genesis.rs` | The start of a history. Legacy: 64 zeros. Format 1: a commitment to the Book's scope, so two Books start differently | `contract.rs`, `foundation/scope.rs` |
| `history/mod.rs` | Declarations only | none |
| `history/ordering.rs` | Order by sequence and predecessor. Never by timestamp | `foundation/versions.rs`, `model/entry.rs` |
| `history/predecessor.rs` | Check that an entry names the commitment before it | `hash_chains/chain_head.rs` |
| `history/continuity.rs` | Check that sequence numbers have no gap between two stated ends | `history/ordering.rs`, `history/predecessor.rs` |
| `history/missing_entries.rs` | List the gaps within the stated ends | `history/ordering.rs` |
| `history/duplicate_entries.rs` | Find a repeated entry id or sequence number | `foundation/identifiers.rs`, `model/entry.rs` |
| `history/fork_detection.rs` | Find two different entries that name the same predecessor. Report both; never pick a winner | `history/predecessor.rs`, `hash_chains/chain_segment.rs` |
| `history/verification.rs` | Run the checks above once and combine their results | the history files, `hash_chains/verification.rs` |
| `hash_chains/mod.rs` | Declarations only | none |
| `hash_chains/chain_head.rs` | The latest commitment with its scope, sequence and version | `digest.rs`, `foundation/scope.rs` |
| `hash_chains/entry_commitment.rs` | Bind one journal to its commitment by calling `commitment.rs` | `commitment.rs`, `canonicalisation/journal_encoding.rs` |
| `hash_chains/chain_segment.rs` | A run of linked entries with both ends stated | `hash_chains/chain_head.rs`, `hash_chains/entry_commitment.rs` |
| `hash_chains/legacy.rs` | Verify the original chain exactly as written | `digest.rs`, `canonicalisation/historical_formats.rs` |
| `hash_chains/versioned_chain.rs` | Link format 1 entries, and record the move from legacy to format 1 | `hash_chains/entry_commitment.rs`, `genesis.rs`, `hash_chains/legacy.rs` |
| `hash_chains/verification.rs` | Walk a segment and check each link and digest | `hash_chains/versioned_chain.rs`, `hash_chains/chain_segment.rs` |

## What moves here from `src/hash_chain.rs`

| Existing item | New home | What must stay the same |
| --- | --- | --- |
| `GENESIS_HASH`, `genesis_stamp`, `compute_entry_hash` | `hash_chains/legacy.rs` | every byte and every result |
| `EntryDigest`, `ChainReport`, `ChainState`, `ChainError`, `chain_state_from_digests` | `hash_chains/verification.rs` | serialized field names; the report must not claim more than it does now |
| `journal_link_order` | `history/ordering.rs` | returns nothing when links fork, loop or leave entries over |

`src/hash_chain.rs` stays as a thin caller of these until every user has moved. Accounting also uses `genesis_stamp` to derive ids
for prepayments, accruals, opening balances and expenses. Those ids are stored, so that function's output may never change, and
the use must be named as id derivation rather than as a chain entry.

Ledger Core uses the `sha2` crate while Common has its own hand-written SHA-256 (OVL-088). Both give standard results. The new
module calls Common, and Common decides which reviewed implementation sits behind it.

## Moving from the old format to the new

Old entries are never re-hashed. The first format 1 entry of a Book uses the last legacy digest as its predecessor and commits
that change of version. A verifier therefore walks one history, using each entry's own format. A Book cannot go back to legacy
format after that entry.

## Results

A check returns one of: `Verified` with the exact range covered, `Broken` with the first failing entry and reason, `Incomplete`
with what is missing, `Unsupported`, or `BudgetExhausted` with the range done so far. Only `Verified` counts as a pass.

`Verified` means the entries supplied are linked and unchanged. It does not mean the history is complete, because a chain cut short
still verifies. Completeness needs a [checkpoint](checkpoints/mod.rs.md) from a trusted source. It also says nothing about whether
the accounting was right. An empty Book is `Verified` with an empty range only when the caller states that none was expected.

## Rules for implementers

- One predicate per rule. `verification`, `recovery_contracts` and `performance` call these; they do not re-check (LC-008).
- Checking in pieces must give the same answer as checking in one pass, wherever the pieces are cut.
- Never repair, relink or re-hash a stored entry. Report it.
- Errors carry entry ids and digests, never amounts or descriptions (LC-037).
- Pure and free of shared state. Different Books may be checked at the same time.
- Database must compare and advance the head in the same transaction as the entry (OVL-165). It must choose that path by record
  type, not by whether a `prev_hash` field happens to be present (OVL-226).

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| INT-01 | Every stored legacy chain in the fixtures | same result as `chain_state_from_digests` |
| INT-02 | One character changed in one entry | `Broken` at that entry |
| INT-03 | Middle entry removed | `Broken`, and the gap is listed |
| INT-04 | Last entry removed, no checkpoint | `Verified` for the shorter range, never "complete" |
| INT-05 | Two entries with the same predecessor | fork reported with both ids |
| INT-06 | Entry moved to another Book under format 1 | `Broken` |
| INT-07 | Clock set back between two entries | order unchanged |
| INT-08 | Legacy entry after a format 1 entry | refused as a downgrade |
| INT-09 | Same history checked whole and in chunks of 1, 7 and 1,000 | identical results |
| INT-10 | Unknown algorithm or version | `Unsupported` |
| INT-11 | Old prepayment id re-derived | identical id |

**Ready to freeze when** INT-01 and INT-11 pass on fixtures taken from both backends and format 1 of
[canonicalisation](../canonicalisation/mod.rs.md) is approved. The legacy files can be built before that.
