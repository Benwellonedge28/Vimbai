# verified.rs design contract

## As built, 2027-01-01

A move an operator can take up again after it stops, with a receipt that says whether the destination may serve. This builds the work package
[`docs/architecture/verified-store-cutover.md`](../../../../docs/architecture/verified-store-cutover.md).

| Rule | Where tested |
| --- | --- |
| A move starts only into an empty destination, or takes up a move it has a note of | `resume_after_interruption_keeps_sequence_and_evidence_complete` |
| A move cut off part way is taken up where it stopped, and arrives whole, in the order it was written, with its journal chain valid | `resume_after_interruption_keeps_sequence_and_evidence_complete`, and the same into PostgreSQL |
| A move is taken up only against the same snapshot of the source and the same stores; otherwise nothing is written | `a_resumed_move_against_a_changed_source_is_refused` |
| The destination is compared with the source by count and SHA-256 digest of every kind and the edges, by every record, and by each Book's trial balance worked out from its journal lines | `a_digest_or_trial_balance_mismatch_blocks_switching` |
| Any difference, or a rehearsal, means the receipt does not let the destination serve | `a_digest_or_trial_balance_mismatch_blocks_switching` |
| A password in a store's name never reaches a receipt or a note | `a_password_never_reaches_a_receipt` |

The note of how far a move got is written after every batch of 100 records, by writing a new file and renaming it over the old one, so a note
is never half written. It is removed when the destination matches; it is kept when it does not, so the operator can see which move it was.

The receipt is JSON, `"receipt": "vimbai-store-move"`, `"format": 1`, and names both stores with their secrets taken out, the snapshot digest,
both manifests, every difference in words, whether the move was taken up again or rehearsed, and `may_switch`. Nothing here points the engine
at the destination. The receipt says whether it may; the operator decides.

From the command line: `vimbai-store-move <from> <to> --verified <note> --receipt <path>`. Run the same command again to carry on after it
stops. It exits 0 only when the destination holds what the source held.

**Owner lane:** Consumer-facing adapters and domains · **Status:** Built · **Acceptance:** the tests above pass on SQLite and PostgreSQL
