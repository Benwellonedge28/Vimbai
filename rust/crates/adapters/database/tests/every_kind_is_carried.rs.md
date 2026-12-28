# every_kind_is_carried.rs

Holds the rules in [dump.rs.md](../src/dump.rs.md). One test reads the source of every crate and application for `RecordKind::new`, leaving out tests, so
a kind added anywhere must also be added to the dump. Write a kind as two plain words in quotes: the test cannot read anything else and says so.

The PostgreSQL case needs `VIMBAI_TEST_POSTGRES` and skips without it.
