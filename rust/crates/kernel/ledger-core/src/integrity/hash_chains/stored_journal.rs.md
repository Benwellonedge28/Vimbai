# integrity/hash_chains/stored_journal.rs

## As built, 2027-01-01, the door for stored entries

`admit_stored(book, stored, original, prev)` is the one door for an entry a Book stores. It refuses an entry for another Book, runs
`check_stored`, and for a reversal requires the entry it takes back and checks, with `check_full_reversal`, that the reversal is its whole
mirror in the same money; only then does it stamp. An original from before format 1 names no Book and may keep its amounts as JSON numbers:
it is read as this Book's, with each number read as its decimal text, and a number past six places is still refused. Accounting's
`write_posting` now calls this instead of `check_stored` and `stamp_stored`.

| Rule | Where it is tested |
| --- | --- |
| The door checks the Book, the balance and a whole reversal before it stamps | `the_door_for_a_stored_entry_checks_its_book_its_balance_and_a_whole_reversal_before_it_stamps` in this file |
| A reversal of an entry in money the Book used to keep is in that money | `an_entry_in_money_the_book_used_to_keep_is_taken_back_in_that_money` in `apps/api-server/tests/money_of_the_book_http.rs` |

## As built, 2027-01-01, later

`check_stored` runs the kernel's own line and balance rules over a stored entry before it is stamped: at least two lines, each on one side
only, no negative amount, nothing past six decimal places, and debits equal to credits in each currency. Lines in the Book's own money are
checked as one currency. Accounting's `write_posting` calls it just before `stamp_stored` and refuses the entry with the kernel's reason.

| Rule | Where it is tested |
| --- | --- |
| A stored entry is checked by the kernel's rules before it is stamped | `the_ledger_checks_a_stored_entry_before_it_is_stamped` in this file |

## As built, 2027-01-01

Format 1 for the journal as Accounting stores it. `entry_from_stored` reads a stored entry's facts into an `Entry`; `stamp_stored`
commits it after the stamp before it and gives 64 hexadecimal characters; `is_format_one` tells an entry written under format 1 by its
`hash_format`. The stored journal is ordered by its links, so its entries are committed at sequence 0. The Book is committed from
`ledger_book`; the money is committed as `recorded_in` or `currency` when the entry says one, and as no code when the lines are in the
Book's own money. The time it was recorded is set by the store after the stamp is taken, so it is committed as empty. An amount that cannot be read is damage, never zero. `hash_chain::chain_state_from_digests` uses it for any entry
that says format 1, so a history that moves from the old stamp to format 1 is walked as one.

| Rule | Where it is tested |
| --- | --- |
| The same stored entry stamps the same; any changed fact, Book, money or status changes the stamp; damage is refused | `a_stored_entry_stamps_the_same_every_time_and_differently_when_any_fact_changes` in this file |
| The independent golden vectors are reproduced byte for byte | `every_format_one_golden_vector_is_reproduced_exactly` in `tests/golden_vectors.rs` |
