use app::actions::ingestion::{draft_mybca_transaction, parse_mybca_email};
use app::banks::{self, ParsedTransaction, Rejection, TransactionDraft};
use app::models::TransactionType;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

const SAMPLE: &str = include_str!("fixtures/mybca/va_payment.html");
const QRIS: &str = include_str!("fixtures/mybca/qris_payment.txt");
const TO_BCA_ACCOUNT: &str = include_str!("fixtures/mybca/transfer_to_bca_account.txt");
const TO_OTHER_BANK: &str = include_str!("fixtures/mybca/transfer_to_other_bank.txt");
const WITHIN_BCA: &str = include_str!("fixtures/mybca/transfer_within_bca.txt");
const BILL: &str = include_str!("fixtures/mybca/bill_payment.txt");
const TOP_UP: &str = include_str!("fixtures/mybca/wallet_top_up.txt");
const QRIS_ABROAD: &str = include_str!("fixtures/mybca/qris_abroad.txt");
const CARDLESS: &str = include_str!("fixtures/mybca/cardless_withdrawal.txt");
const QRIS_TRANSFER: &str = include_str!("fixtures/mybca/qris_transfer.txt");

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
            kind: TransactionType::Transfer,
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
    let unknown = SAMPLE.replace("Transfer to BCA Virtual\n                Account", "Flazz Top Up");
    assert!(review(parse(&unknown)).contains("Flazz Top Up"));

    let no_reference = SAMPLE.replace("1234567890123456789012TVA0000000001", "");
    assert!(review(parse(&no_reference)).contains("reference no."));

    let bad_date = SAMPLE.replace("04 Dec 2026 05:38:45", "2026-12-04 05:38");
    assert!(review(parse(&bad_date)).contains("Unreadable"));

    assert!(review(parse("Hello, this is not a transaction.")).contains("status"));
}

#[test]
fn a_date_far_from_the_email_goes_to_review() {
    let late = parse_mybca_email(SAMPLE, "2026-12-06T00:00:00Z".parse().unwrap());
    assert!(review(late).contains("more than two days"));

    let a_day_late = parse_mybca_email(SAMPLE, "2026-12-05T01:00:00Z".parse().unwrap());
    assert!(a_day_late.is_ok(), "some notifications arrive a day late");
}

#[test]
fn the_account_mask_is_lowercased() {
    let upper = SAMPLE.replace("1234xxxx56", "1234XXXX56");
    assert_eq!(parse(&upper).unwrap().account_mask, "1234xxxx56");
}

fn at(utc: &str) -> Timestamp {
    utc.parse().unwrap()
}

#[test]
fn a_qris_payment_is_an_expense_to_the_merchant() {
    let received = at("2026-12-01T21:08:32Z");

    assert_eq!(
        parse_mybca_email(QRIS, received).unwrap(),
        ParsedTransaction {
            kind: TransactionType::Expense,
            amount: decimal("119490.00"),
            fee: decimal("0.00"),
            occurred_at: received,
            account_mask: "1234xxxx56".to_owned(),
            counterparty: Some("Shopee Indonesia".to_owned()),
            description: "QRIS Payment".to_owned(),
            reference: "1234567890123456789012QRS0000000001".to_owned(),
        }
    );
}

#[test]
fn the_type_can_be_labelled_type_of_transaction() {
    let relabelled = QRIS.replace("Transaction Type", "Type of Transaction");
    let parsed = parse_mybca_email(&relabelled, at("2026-12-01T21:08:32Z")).unwrap();

    assert_eq!(parsed.kind, TransactionType::Expense);
    assert_eq!(parsed.description, "QRIS Payment");
}

#[test]
fn a_transfer_to_the_holders_own_bca_account_is_a_transfer() {
    let received = at("2026-11-25T03:48:18Z");

    assert_eq!(
        parse_mybca_email(TO_BCA_ACCOUNT, received).unwrap(),
        ParsedTransaction {
            kind: TransactionType::Transfer,
            amount: decimal("3660000.00"),
            fee: decimal("0.00"),
            occurred_at: received,
            account_mask: "1234xxxx56".to_owned(),
            counterparty: Some("BUDI SANTOSO".to_owned()),
            description: "Transfer to BCA Account".to_owned(),
            reference: "1234567890123456789012TPK0000000001".to_owned(),
        }
    );
}

#[test]
fn a_bi_fast_transfer_to_another_bank_keeps_its_fee() {
    let received = at("2026-11-16T08:35:38Z");

    assert_eq!(
        parse_mybca_email(TO_OTHER_BANK, received).unwrap(),
        ParsedTransaction {
            kind: TransactionType::Transfer,
            amount: decimal("5000000.00"),
            fee: decimal("2500.00"),
            occurred_at: received,
            account_mask: "1234xxxx56".to_owned(),
            counterparty: Some("BUDI SANTOSO".to_owned()),
            description: "Transfer to BANK BRI".to_owned(),
            reference: "20261116CENAIDJA00000000001".to_owned(),
        }
    );
}

#[test]
fn a_transfer_to_a_bank_without_the_bank_prefix_is_read() {
    let to_seabank = TO_OTHER_BANK.replace("Transfer to BANK BRI", "Transfer to SEABANK");
    let parsed = parse_mybca_email(&to_seabank, at("2026-11-16T08:35:38Z")).unwrap();

    assert_eq!(parsed.kind, TransactionType::Transfer);
    assert_eq!(parsed.description, "Transfer to SEABANK");
}

#[test]
fn a_transfer_to_someone_else_is_an_expense_described_by_its_remarks() {
    let to_friend = TO_OTHER_BANK
        .replace("Beneficiary Name\t:\tBUDI SANTOSO", "Beneficiary Name\t:\tSITI RAHAYU")
        .replace("Remarks\t:\t-", "Remarks\t:\tRent December");
    let parsed = parse_mybca_email(&to_friend, at("2026-11-16T08:35:38Z")).unwrap();

    assert_eq!(parsed.kind, TransactionType::Expense);
    assert_eq!(parsed.counterparty.as_deref(), Some("SITI RAHAYU"));
    assert_eq!(parsed.description, "Rent December");
}

#[test]
fn a_rejected_email_still_drafts_what_it_states() {
    let unknown = QRIS.replace("QRIS Payment", "Flazz Top Up");
    assert!(review(parse_mybca_email(&unknown, at("2026-12-01T21:08:32Z"))).contains("Flazz Top Up"));

    assert_eq!(
        draft_mybca_transaction(&unknown),
        TransactionDraft {
            kind: None,
            amount: Some(decimal("119490.00")),
            fee: Some(decimal("0.00")),
            occurred_at: Some(at("2026-12-01T21:08:32Z")),
            account_mask: Some("1234xxxx56".to_owned()),
            counterparty: Some("Shopee Indonesia".to_owned()),
            description: Some("Flazz Top Up".to_owned()),
        }
    );
    assert_eq!(
        draft_mybca_transaction("Not a bank email."),
        TransactionDraft::default()
    );
}

#[test]
fn a_dash_means_no_value() {
    let no_fee = TO_OTHER_BANK.replace("Fee\t:\tIDR 2,500.00", "Fee\t:\t-\nTotal Transfer\t:\t-");
    let parsed = parse_mybca_email(&no_fee, at("2026-11-16T08:35:38Z")).unwrap();

    assert_eq!(parsed.amount, decimal("5000000.00"));
    assert_eq!(parsed.fee, decimal("0.00"));
}

#[test]
fn registered_banks_and_readers_are_unique() {
    let keys: std::collections::HashSet<_> = banks::BANKS.iter().map(|bank| bank.key()).collect();
    let readers: std::collections::HashSet<_> = banks::BANKS.iter().map(|bank| bank.parser().0).collect();

    assert_eq!(keys.len(), banks::BANKS.len());
    assert_eq!(readers.len(), banks::BANKS.len());
    assert!(banks::find("bca").is_some());
    assert!(banks::find("nope").is_none());
}

#[test]
fn a_wallet_top_up_is_a_transfer_without_the_masked_name_as_description() {
    let parsed = parse_mybca_email(TOP_UP, at("2026-10-21T11:40:41Z")).unwrap();

    assert_eq!(parsed.kind, TransactionType::Transfer);
    assert_eq!(parsed.amount, decimal("30000.00"));
    assert_eq!(
        parsed.counterparty.as_deref(),
        Some("PT AIRPAY INTERNATIONAL INDONE / SHOPEEPAY")
    );
    assert_eq!(parsed.description, "Transfer to BCA Virtual Account");
}

#[test]
fn a_virtual_account_payment_to_a_shop_stays_an_expense() {
    let shop = TOP_UP.replace("INDONE / SHOPEEPAY", "INDONE / SHOPEE");
    let parsed = parse_mybca_email(&shop, at("2026-10-21T11:40:41Z")).unwrap();

    assert_eq!(parsed.kind, TransactionType::Expense);
}

#[test]
fn a_transfer_within_bca_reads_its_transfer_amount() {
    let parsed = parse_mybca_email(WITHIN_BCA, at("2026-10-15T13:12:25Z")).unwrap();

    assert_eq!(parsed.kind, TransactionType::Expense);
    assert_eq!(parsed.amount, decimal("106000.00"));
    assert_eq!(parsed.fee, decimal("0.00"));
    assert_eq!(parsed.counterparty.as_deref(), Some("SITI RAHAYU"));
    assert_eq!(parsed.description, "grab");
}

#[test]
fn a_bill_keeps_its_admin_fee_apart() {
    let parsed = parse_mybca_email(BILL, at("2026-09-07T12:25:02Z")).unwrap();

    assert_eq!(parsed.kind, TransactionType::Expense);
    assert_eq!(parsed.amount, decimal("495238.00"));
    assert_eq!(parsed.fee, decimal("1750.00"));
    assert_eq!(parsed.reference, "3EEDC652-50A2-4404-B9DF-000000000001");
}

#[test]
fn a_qris_payment_abroad_records_the_rupiah_charged() {
    let parsed = parse_mybca_email(QRIS_ABROAD, at("2026-10-12T04:19:20Z")).unwrap();

    assert_eq!(parsed.kind, TransactionType::Expense);
    assert_eq!(parsed.amount, decimal("22260.65"));
    assert_eq!(parsed.fee, decimal("0.00"));
    assert_eq!(parsed.counterparty.as_deref(), Some("KEDAI KOPI"));
}

#[test]
fn a_cardless_withdrawal_is_a_transfer() {
    let parsed = parse_mybca_email(CARDLESS, at("2026-03-03T08:59:00Z")).unwrap();

    assert_eq!(parsed.kind, TransactionType::Transfer);
    assert_eq!(parsed.amount, decimal("100000.00"));
    assert_eq!(parsed.counterparty, None);
    assert_eq!(parsed.description, "Cardless - Withdraw Cash");
}

#[test]
fn a_qris_transfer_to_someone_else_is_an_expense() {
    let parsed = parse_mybca_email(QRIS_TRANSFER, at("2026-11-02T01:35:51Z")).unwrap();

    assert_eq!(parsed.kind, TransactionType::Expense);
    assert_eq!(parsed.amount, decimal("10000.00"));
    assert_eq!(parsed.fee, decimal("0.00"));
    assert_eq!(parsed.counterparty.as_deref(), Some("SITI RAHAYU"));
    assert_eq!(parsed.description, "QRIS Transfer");
}
