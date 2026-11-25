use rust_de_week4::{RawTransaction, validate};

#[test]
fn fixture_can_be_deserialized_without_parsing_amounts() {
    let mut reader =
        csv::Reader::from_reader(include_bytes!("../data/transactions.csv").as_slice());
    let rows = reader
        .deserialize::<RawTransaction>()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(rows.len(), 8);
    assert_eq!(rows[6].amount_cents, "oops");
}

#[test]
#[ignore = "W4.1: validate rows and preserve useful rejection reasons"]
fn validation_separates_five_accepted_from_three_rejected() {
    let mut reader =
        csv::Reader::from_reader(include_bytes!("../data/transactions.csv").as_slice());
    let mut accepted = 0;
    let mut rejected = 0;
    for raw in reader.deserialize::<RawTransaction>() {
        match validate(raw.unwrap()) {
            Ok(_) => accepted += 1,
            Err(reason) => {
                assert!(!reason.is_empty());
                rejected += 1;
            }
        }
    }
    assert_eq!((accepted, rejected), (5, 3));
}

#[test]
#[ignore = "W4.1: trim text and handle quoted CSV fields"]
fn quoted_customer_and_blank_id() {
    let mut reader = csv::Reader::from_reader(
        b"transaction_id,customer,amount_cents\nt8,\"Smith, Jane\",0\n".as_slice(),
    );
    let raw = reader
        .deserialize::<RawTransaction>()
        .next()
        .unwrap()
        .unwrap();
    let clean = validate(raw).unwrap();
    assert_eq!(clean.customer, "Smith, Jane");
    assert_eq!(clean.amount_cents, 0);
    assert!(
        validate(RawTransaction {
            transaction_id: "  ".into(),
            customer: "Alice".into(),
            amount_cents: "5".into(),
        })
        .is_err()
    );
}
