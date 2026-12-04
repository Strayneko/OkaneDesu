use app::actions::ingestion::{ParsedTransaction, Rejection, parse_mybca_email};
use app::models::TransactionType;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

const SAMPLE: &str = include_str!("fixtures/mybca/va_payment.html");

/// 04 Dec 2026 05:38:45 WIB, the sample's transaction date.
fn received_at() -> Timestamp {
    "2026-12-03T22:38:45Z".parse().unwrap()
}

fn decimal(text: &str) -> Decimal {
    text.parse().unwrap()
}

fn parse(body: &str) -> Result<ParsedTransaction, Rejection> {
    parse_mybca_email(body, received_at())
}

fn with_amounts(pay: &str, total: &str) -> String {
    SAMPLE
        .replace(
            "<span>IDR 36,000.00</span>\n            <span class=\"label\">Total Payment",
            &format!("<span>{pay}</span>\n            <span class=\"label\">Total Payment"),
        )
        .replace(
            "Total Payment</span><span class=\"colon\">:</span><span>IDR 36,000.00",
            &format!("Total Payment</span><span class=\"colon\">:</span><span>{total}"),
        )
}

fn review(result: Result<ParsedTransaction, Rejection>) -> String {
    match result {
        Err(Rejection::Review(reason)) => reason,
        other => panic!("expected review, got {other:?}"),
    }
}

#[test]
fn the_va_payment_sample_is_read() {
    let parsed = parse(SAMPLE).unwrap();

    assert_eq!(
        parsed,
        ParsedTransaction {
            kind: TransactionType::Expense,
            amount: decimal("36000.00"),
            fee: decimal("0.00"),
            occurred_at: received_at(),
            account_mask: "1234xxxx56".to_owned(),
            counterparty: Some("PT VISIONET INTERNASIONAL / OVO".to_owned()),
            description: "Transfer to BCA Virtual Account".to_owned(),
            reference: "1234567890123456789012TVA0000000001".to_owned(),
        }
    );
}

#[test]
fn table_and_plain_text_layouts_read_the_same() {
    let table = "<table><tr><td>Status</td><td>:</td><td>Successful</td></tr>\
        <tr><td>Transaction Date</td><td>: 04 Dec 2026 05:38:45</td></tr>\
        <tr><td>Transfer Type</td><td>:</td><td>Transfer to BCA&nbsp;Virtual Account</td></tr>\
        <tr><td>Source of Fund</td><td>:</td><td>1234xxxx56</td></tr>\
        <tr><td>Company/Product Name</td><td>:</td><td>PT VISIONET INTERNASIONAL / OVO</td></tr>\
        <tr><td>Pay Amount</td><td>:</td><td>IDR 36,000.00</td></tr>\
        <tr><td>Total Payment</td><td>:</td><td>IDR 36,000.00</td></tr>\
        <tr><td>Description</td><td>:</td><td></td></tr>\
        <tr><td>Reference No.</td><td>:</td><td>1234567890123456789012TVA0000000001</td></tr></table>";
    let text = "Status : Successful\nTransaction Date : 04 Dec 2026 05:38:45\n\
        Transfer Type : Transfer to BCA Virtual Account\nSource of Fund : 1234xxxx56\n\
        Company/Product Name : PT VISIONET INTERNASIONAL / OVO\nPay Amount : IDR 36,000.00\n\
        Total Payment : IDR 36,000.00\nDescription :\nReference No. : 1234567890123456789012TVA0000000001\n";

    let sample = parse(SAMPLE).unwrap();
    assert_eq!(parse(table).unwrap(), sample);
    assert_eq!(parse(text).unwrap(), sample);
}

#[test]
fn amounts_need_grouped_thousands_and_two_decimals() {
    let amount = |pay: &str| parse(&with_amounts(pay, pay)).map(|parsed| parsed.amount);

    assert_eq!(amount("IDR 1,000,000.00").unwrap(), decimal("1000000.00"));
    assert_eq!(amount("IDR 0.50").unwrap(), decimal("0.50"));
    for wrong in [
        "IDR 36,000",
        "IDR 36000.00",
        "IDR 36,000.0",
        "USD 36,000.00",
        "IDR 3,6000.00",
        "IDR 0.00",
    ] {
        assert!(
            matches!(amount(wrong), Err(Rejection::Review(_))),
            "{wrong} was accepted"
        );
    }
}

#[test]
fn the_fee_is_total_minus_pay_amount() {
    let parsed = parse(&with_amounts("IDR 36,000.00", "IDR 37,500.00")).unwrap();
    assert_eq!(parsed.fee, decimal("1500.00"));

    let reason = review(parse(&with_amounts("IDR 36,000.00", "IDR 35,000.00")));
    assert!(reason.contains("less than"), "{reason}");
}

#[test]
fn a_failed_transaction_is_ignored() {
    let failed = SAMPLE.replace("<span>Successful</span>", "<span>Failed</span>");
    assert_eq!(
        parse(&failed),
        Err(Rejection::Ignore("Transaction status is \"Failed\".".to_owned()))
    );
}

#[test]
fn unknown_or_incomplete_emails_go_to_review() {
    let unknown = SAMPLE.replace("Transfer to BCA Virtual\n                Account", "QRIS Payment");
    assert!(review(parse(&unknown)).contains("QRIS Payment"));

    let no_reference = SAMPLE.replace("1234567890123456789012TVA0000000001", "");
    assert!(review(parse(&no_reference)).contains("reference no."));

    let bad_date = SAMPLE.replace("04 Dec 2026 05:38:45", "2026-12-04 05:38");
    assert!(review(parse(&bad_date)).contains("Unreadable"));

    assert!(review(parse("Hello, this is not a transaction.")).contains("status"));
}

#[test]
fn a_date_far_from_the_email_goes_to_review() {
    let late = parse_mybca_email(SAMPLE, "2026-12-06T00:00:00Z".parse().unwrap());
    assert!(review(late).contains("more than a day"));
}

#[test]
fn the_account_mask_is_lowercased() {
    let upper = SAMPLE.replace("1234xxxx56", "1234XXXX56");
    assert_eq!(parse(&upper).unwrap().account_mask, "1234xxxx56");
}
