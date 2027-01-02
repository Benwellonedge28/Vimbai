//! What every store must do to be a store Vimbai will run on.
//!
//! The trait is the swap boundary, so it is not enough that a provider compiles: a provider that answers a Book's
//! records in a different order, or lets one Book see another's, is a different system of record wearing the same trait.
//! This suite is the executable form of the portability claim, and every provider Vimbai offers runs it: the in-memory
//! graph, the file store, SQLite, and Postgres when a server is available.
//!
//! It deliberately tests the contract, not the dialect: nothing here names SQL, Cypher or a column. A provider is free to
//! be clever underneath as long as these answers come out the same.

use serde_json::{json, Value};
use vimbai_store::read::field;
use vimbai_store::{BookScope, BookTextQuery, Graph, StoreError, JOURNAL_ENTRY, LEDGER_ACCOUNT};

fn book_scope(book: &str) -> BookScope {
    BookScope::new("user-1", book)
}

/// A record as the engine writes one: the store keeps the id it is given rather than inventing one, because the id is
/// what a Book's ordering and its cursors are built on.
fn an_account(book: &str, id: &str, number: &str, name: &str) -> Value {
    json!({
        "id": id,
        "book_id": book,
        "user_id": "user-1",
        "account_number": number,
        "name": name,
        "account_type": "asset",
        "normal_balance": "debit",
    })
}

/// Every rule a store must keep, run against one open store.
pub fn every_rule(graph: &(impl Graph + Sync + ?Sized), book: &str) {
    let scope = book_scope(book);
    // a store Vimbai runs on says what it can do, and can hold a relationship: a Book whose records are not joined to
    // each other is not a Book Vimbai can move or dump faithfully
    let can = graph.capabilities();
    assert!(!can.name.is_empty(), "a store names itself in a refusal");
    assert!(
        can.edges,
        "{} must hold relationships between records",
        can.name
    );

    let elsewhere = book_scope(&format!("{book}-elsewhere"));

    // a record arrives as it was written, under the Book it was written in
    let written = graph
        .store_create(
            LEDGER_ACCOUNT,
            &scope,
            an_account(book, &format!("{book}-0001"), "1010", "Bank"),
        )
        .expect("a store accepts a record");
    let id = field(&written, "id").to_string();
    assert!(!id.is_empty(), "a stored record has an id");
    assert_eq!(field(&written, "account_number"), "1010");

    let read = graph
        .store_get(LEDGER_ACCOUNT, &scope, &id)
        .expect("a store answers a record it holds");
    assert_eq!(field(&read, "name"), "Bank");

    // a Book is a wall: another Book holds nothing, and cannot reach this record by id
    assert!(
        graph
            .store_list(LEDGER_ACCOUNT, &elsewhere, 10)
            .expect("a store answers an empty Book")
            .is_empty(),
        "another Book must not see this Book's records"
    );
    assert!(
        graph.store_get(LEDGER_ACCOUNT, &elsewhere, &id).is_err(),
        "another Book must not reach a record by its id"
    );

    // a kind is a wall too: an entry is not an account
    assert!(
        graph
            .store_list(JOURNAL_ENTRY, &scope, 10)
            .expect("a store answers a kind it holds nothing of")
            .is_empty(),
        "a record must not appear under another kind"
    );

    // an update changes what was named and leaves the rest
    let patched = graph
        .store_update(LEDGER_ACCOUNT, &scope, &id, json!({"name": "Bank account"}))
        .expect("a store updates a record it holds");
    assert_eq!(field(&patched, "name"), "Bank account");
    assert_eq!(
        field(&patched, "account_number"),
        "1010",
        "an update leaves what it did not name"
    );

    // a figure arrives to the last digit, as text: a store that rounds is a store that loses money
    let exact = graph
        .store_create(
            LEDGER_ACCOUNT,
            &scope,
            json!({
                "id": format!("{book}-0002"),
                "book_id": book,
                "user_id": "user-1",
                "account_number": "1011",
                "name": "Exact",
                "account_type": "asset",
                "normal_balance": "debit",
                "balance": "1234567890.123456",
            }),
        )
        .expect("a store accepts a figure");
    assert_eq!(
        field(&exact, "balance"),
        "1234567890.123456",
        "a store must not round a figure"
    );

    // a listing is in id order, newest first, and a page past a cursor neither skips a row nor repeats one
    let mut written_ids = vec![id.clone(), field(&exact, "id").to_string()];
    for (at, number) in ["2000", "2001", "2002", "2003"].iter().enumerate() {
        let row = graph
            .store_create(
                LEDGER_ACCOUNT,
                &scope,
                an_account(book, &format!("{book}-000{}", at + 3), number, "Row"),
            )
            .expect("a store accepts a record");
        written_ids.push(field(&row, "id").to_string());
    }
    let listed: Vec<String> = graph
        .store_list(LEDGER_ACCOUNT, &scope, 100)
        .expect("a store lists")
        .iter()
        .map(|row| field(row, "id").to_string())
        .collect();
    let mut expected = written_ids.clone();
    expected.sort();
    let mut seen = listed.clone();
    seen.sort();
    assert_eq!(
        seen, expected,
        "a listing holds every record of the Book, each once"
    );

    // a page from a place is in id order and starts after the place: an id never moves, so a client walking pages cannot
    // skip a record written while it was reading the last one
    let page = graph
        .store_list_after(LEDGER_ACCOUNT, &scope, &expected[1], 100)
        .expect("a store seeks past a place");
    let after: Vec<String> = page
        .iter()
        .map(|row| field(row, "id").to_string())
        .collect();
    assert_eq!(
        after,
        expected[2..].to_vec(),
        "a page past a place holds exactly the rows after it, in id order"
    );

    let latest = BookTextQuery {
        equals: Some(("name", "Row")),
        missing: None,
        order_by: "account_number",
        descending: true,
        after_id: None,
        limit: 1,
    };
    let matched = graph
        .store_list_by_text(LEDGER_ACCOUNT, &scope, latest)
        .unwrap();
    assert_eq!(matched.len(), 1);
    assert_eq!(field(&matched[0], "account_number"), "2003");
    assert!(graph
        .store_list_by_text(LEDGER_ACCOUNT, &elsewhere, latest)
        .unwrap()
        .is_empty());
    let seeked = graph
        .store_list_by_text(
            LEDGER_ACCOUNT,
            &scope,
            BookTextQuery {
                order_by: "id",
                descending: false,
                after_id: Some(&expected[3]),
                ..latest
            },
        )
        .unwrap();
    assert_eq!(field(&seeked[0], "id"), expected[4]);

    let records = vimbai_store::Records::new(graph, LEDGER_ACCOUNT);
    let archive_kind = vimbai_store::RecordKind::new("ConformanceRevision", "OWNS_TEST_REVISION");
    let history = vimbai_store::Records::new(graph, archive_kind);
    let archive_id = format!("{book}-archive");
    records
        .archive_revision(
            &scope,
            &id,
            "",
            &json!({"revision": "second", "name": "Changed"}),
            archive_kind,
            &json!({"id": archive_id, "prior": "Bank account"}),
        )
        .expect("archive and update in one write");
    assert_eq!(
        history.get(&scope, &archive_id).unwrap()["prior"],
        "Bank account"
    );
    assert!(history.get(&elsewhere, &archive_id).is_err());
    assert!(records
        .archive_revision(
            &scope,
            &id,
            "second",
            &json!({"revision": "third", "name": "Invalid"}),
            archive_kind,
            &json!({"id": archive_id})
        )
        .is_err());
    assert_eq!(records.get(&scope, &id).unwrap()["revision"], "second");
    assert_eq!(records.get(&scope, &id).unwrap()["name"], "Changed");
    assert_eq!(history.list(&scope, 10).unwrap().len(), 1);

    let expired = records.archive_revision_guarded(
        &scope,
        &id,
        vimbai_store::RevisionGuard {
            expected_revision: "second",
            expires_at_unix_seconds: Some(0),
        },
        &json!({"revision": "expired"}),
        archive_kind,
        &json!({"id": format!("{book}-expired")}),
    );
    assert!(matches!(expired, Err(StoreError::Conflict(_))));
    assert_eq!(records.get(&scope, &id).unwrap()["revision"], "second");
    assert_eq!(history.list(&scope, 10).unwrap().len(), 1);

    let attempt = |revision: &str| {
        records.archive_revision(
            &scope,
            &id,
            "second",
            &json!({"revision": revision}),
            archive_kind,
            &json!({"id": format!("{book}-{revision}"), "prior": "Changed"}),
        )
    };
    let (left, right) = std::thread::scope(|threads| {
        let left = threads.spawn(|| attempt("left"));
        let right = threads.spawn(|| attempt("right"));
        (left.join().unwrap(), right.join().unwrap())
    });
    assert!(
        left.is_ok() ^ right.is_ok(),
        "one concurrent update must win"
    );
    let refused = if left.is_err() { left } else { right };
    assert!(matches!(refused, Err(StoreError::Conflict(_))));
    assert_eq!(history.list(&scope, 10).unwrap().len(), 2);

    // deleting removes it, and deleting it again is refused rather than quietly fine
    graph
        .store_delete(LEDGER_ACCOUNT, &scope, &id)
        .expect("a store deletes a record it holds");
    assert!(
        graph.store_get(LEDGER_ACCOUNT, &scope, &id).is_err(),
        "a deleted record is gone"
    );
    assert!(
        graph.store_delete(LEDGER_ACCOUNT, &scope, &id).is_err(),
        "deleting what is not there is refused"
    );
}

/// The same rule for edges: a store may decline to hold them, it may not pretend it does.
pub fn edges_are_data_or_refused(
    graph: &(impl Graph + ?Sized),
    book: &str,
) -> Result<(), StoreError> {
    let scope = book_scope(book);
    let from = graph.store_create(
        LEDGER_ACCOUNT,
        &scope,
        an_account(book, &format!("{book}-0001"), "3000", "One"),
    )?;
    let to = graph.store_create(
        LEDGER_ACCOUNT,
        &scope,
        an_account(book, &format!("{book}-0002"), "3001", "Two"),
    )?;
    graph.create_edge(field(&from, "id"), "DEBITED", field(&to, "id"))?;
    let edges = graph.all_edges()?;
    assert!(
        edges.iter().any(|(a, label, b)| label == "DEBITED"
            && a == field(&from, "id")
            && b == field(&to, "id")),
        "an edge written is an edge reported"
    );
    Ok(())
}

/// A kind of this run's own, so a shared database's leftovers from another run cannot change the count.
fn a_kind_of_its_own(name: &str) -> vimbai_store::RecordKind {
    let label: &'static str = Box::leak(format!("Conformance{name}").into_boxed_str());
    let edge: &'static str =
        Box::leak(format!("OWNS_CONFORMANCE_{}", name.to_uppercase()).into_boxed_str());
    vimbai_store::RecordKind::new(label, edge)
}

/// Every record of a kind is read, however many there are: a listing capped at a fixed number once left the oldest
/// people out of signing in and the oldest records out of a move. `how_many` is more than one page, so the read has to
/// go past the first page to pass, and the ids are written out of order so the store, not the writer, puts them in it.
pub fn every_record_is_read_past_any_page(
    graph: &(impl Graph + Sync + ?Sized),
    name: &str,
    how_many: usize,
) {
    use vimbai_store::PlatformRecords;
    let kind = a_kind_of_its_own(name);
    let records = PlatformRecords::new(graph, kind);
    // a fixed stride through the numbers visits each once, in an order nothing like the sorted one
    let stride = 7919;
    for n in 0..how_many {
        let id = format!("r-{:06}", (n * stride) % how_many);
        records
            .create(&json!({"id": id, "n": (n * stride) % how_many}))
            .expect("a record");
    }
    assert_eq!(
        records.count().expect("a count"),
        how_many,
        "the store counts every one"
    );
    let first = records.page(None, 1000).expect("a page");
    assert_eq!(
        first.len(),
        1000.min(how_many),
        "a page is as long as asked"
    );
    assert_eq!(
        field(&first[0], "id"),
        "r-000000",
        "pages start at the lowest id"
    );
    let after = field(first.last().expect("a last"), "id").to_string();
    let second = records.page(Some(&after), 1000).expect("the next page");
    assert!(
        second.iter().all(|row| field(row, "id") > after.as_str()),
        "the next page starts after the last id of the one before"
    );
    let every = records.every().expect("every record");
    assert_eq!(
        every.len(),
        how_many,
        "nothing is left out past the first page"
    );
    let ids: Vec<&str> = every.iter().map(|row| field(row, "id")).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(ids, sorted, "in the order of the ids, each once");
}

/// A person and a ledger account are kept apart: reading the people reads no ledger account, whatever either holds.
pub fn a_person_is_not_a_ledger_account(graph: &(impl Graph + Sync + ?Sized), book: &str) {
    use vimbai_store::{PlatformRecords, PERSON};
    let scope = book_scope(book);
    let person = format!("{book}-person");
    PlatformRecords::new(graph, PERSON)
        .create(&json!({"id": person, "email": format!("{book}@example.test"), "status": "active"}))
        .expect("a person");
    graph
        .store_create(
            LEDGER_ACCOUNT,
            &scope,
            an_account(book, &format!("{book}-ledger"), "1010", "Bank"),
        )
        .expect("a ledger account");
    let people = PlatformRecords::new(graph, PERSON)
        .every()
        .expect("the people");
    assert!(
        people.iter().any(|row| field(row, "id") == person),
        "the person is found"
    );
    assert!(
        people
            .iter()
            .all(|row| field(row, "account_number").is_empty()),
        "no ledger account is read as a person"
    );
    let ledger = vimbai_store::Records::new(graph, LEDGER_ACCOUNT)
        .every(&scope)
        .expect("the chart");
    assert!(
        ledger.iter().all(|row| field(row, "id") != person),
        "no person is read as a ledger account"
    );
}

/// A whole store is taken, written out as text, read back, restored into another store and compared: every kind by count
/// and digest, every record, and every edge. `from` and `to` are two different stores, and `to` starts empty; `from` may
/// already hold records, and they are carried too.
///
/// This is the proof the roadmap asks of the database: a copy that arrives changed, short, or doubled is caught here, on
/// whichever pair of stores runs it.
pub fn a_full_copy_is_taken_restored_and_compared(
    from: &(impl Graph + Sync + ?Sized),
    to: &(impl Graph + Sync + ?Sized),
    book: &str,
) {
    use vimbai_store::dump::{Dump, KINDS, KINDS_OF_OTHER_CRATES};
    use vimbai_store::PlatformRecords;

    assert!(
        to.kinds_held().expect("the destination").is_empty(),
        "the destination starts empty"
    );
    let before = Dump::everything(from).expect("what the source held");
    let mut written = before.records.len();
    for kind in KINDS.iter().chain(KINDS_OF_OTHER_CRATES.iter()) {
        let records = PlatformRecords::new(from, *kind);
        for n in 0..3 {
            let mut record = json!({
                "id": format!("{}-{book}-{n}", kind.label),
                "amount": format!("{n}12345678901234567.00000{}", n + 1),
                "note": format!("written {n}, with \"quotes\", a tab\tand ümlauts"),
                "nested": {"b": [n, "two"], "a": null},
            });
            // a person belongs to no Book; everything else here belongs to this one
            if kind.label != vimbai_store::PERSON.label {
                record["book_id"] = json!(book);
                record["user_id"] = json!("user-1");
            }
            // evidence that is only ever appended is written here as a restore writes it
            record["restored"] = json!(true);
            records
                .reinstate(&record)
                .unwrap_or_else(|error| panic!("a {}: {error}", kind.label));
            written += 1;
        }
    }
    let pairs = [
        (vimbai_store::PERSON.label, LEDGER_ACCOUNT.label),
        (LEDGER_ACCOUNT.label, JOURNAL_ENTRY.label),
    ];
    for (left, right) in pairs {
        let (one, other) = (format!("{left}-{book}-0"), format!("{right}-{book}-1"));
        from.create_edge(&one, "CONFORMS_TO", &other)
            .expect("an edge");
        // the same edge again is still one edge
        from.create_edge(&one, "CONFORMS_TO", &other)
            .expect("an edge again");
    }

    let taken = Dump::everything(from).expect("the whole store");
    assert_eq!(taken.records.len(), written, "every record was taken");
    assert_eq!(
        taken.edges.len(),
        before.edges.len() + pairs.len(),
        "each edge once"
    );
    let manifest = taken.manifest();
    assert_eq!(manifest.records(), written);

    let read = Dump::from_text(&taken.to_text()).expect("the dump read back");
    assert_eq!(read.manifest(), manifest, "writing it out changes nothing");
    read.restore(to).expect("restored");

    let arrived = Dump::everything(to).expect("what arrived");
    assert_eq!(arrived.differences(&taken), Vec::<String>::new());
    assert_eq!(
        manifest.differences(&arrived.manifest()),
        Vec::<String>::new()
    );
    assert_eq!(arrived.manifest().digest(), manifest.digest());
    for kind in KINDS.iter().chain(KINDS_OF_OTHER_CRATES.iter()) {
        assert_eq!(
            PlatformRecords::new(to, *kind).count().expect("a count"),
            PlatformRecords::new(from, *kind).count().expect("a count"),
            "{}",
            kind.label
        );
    }
}
