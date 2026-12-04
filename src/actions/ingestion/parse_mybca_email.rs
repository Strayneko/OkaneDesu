use std::collections::HashMap;

use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::DateTime;

use crate::actions::transactions::to_wib_timestamp;
use crate::banks::{ParsedTransaction, Rejection};
use crate::models::TransactionType;

const LABELS: &[&str] = &[
    "status",
    "transaction date",
    "transaction type",
    "type of transaction",
    "transfer type",
    "source of fund",
    "source currency",
    "bca virtual account no.",
    "name",
    "company/product name",
    "payment to",
    "merchant location",
    "beneficiary account",
    "beneficiary account no.",
    "beneficiary name",
    "beneficiary bank",
    "target currency",
    "target amount",
    "exchange rate",
    "pay amount",
    "amount",
    "fee",
    "total payment",
    "transfer method",
    "transaction purpose",
    "description",
    "remarks",
    "reference no.",
    "transfer amount",
    "transfer currency",
    "billdesc",
    "bill total",
    "admin fee",
    "acquirer",
    "merchant pan",
    "terminal id",
    "customer pan",
    "rrn",
    "beneficiary pan",
    "sender name",
    "total transfer",
    "phone no.",
    "atm code",
];

/// Products in "Company/Product Name" that top up the holder's own e-wallet.
const WALLET_TOP_UPS: [&str; 5] = ["shopeepay", "ovo", "gopay topup", "go-pay topup", "dana"];

/// Reads a MyBCA notification without relying on its HTML layout, only on `Label : Value` pairs.
pub fn parse_mybca_email(body: &str, received_at: Timestamp) -> Result<ParsedTransaction, Rejection> {
    let pieces = text_pieces(body);
    let fields = read_fields(&pieces);
    let field = |label: &str| fields.get(label).map(String::as_str).filter(|value| !value.is_empty());
    let required = |label: &str| field(label).ok_or_else(|| Rejection::Review(format!("Missing \"{label}\".")));

    let status = required("status")?;
    if !status.eq_ignore_ascii_case("successful") {
        return Err(Rejection::Ignore(format!("Transaction status is \"{status}\".")));
    }

    let transfer_type =
        transfer_type_of(&field).ok_or_else(|| Rejection::Review("Missing \"transfer type\".".to_owned()))?;
    let kind = kind_of(transfer_type, sent_to_self(&field, &pieces), is_wallet_top_up(&field))
        .ok_or_else(|| Rejection::Review(format!("Unknown transfer type \"{transfer_type}\".")))?;

    let date = required("transaction date")?;
    let occurred_at =
        read_date(date).ok_or_else(|| Rejection::Review(format!("Unreadable transaction date \"{date}\".")))?;
    // Some notifications arrive more than a day late, so allow two...
    if occurred_at < received_at - 48.hours() || occurred_at > received_at + 48.hours() {
        return Err(Rejection::Review(format!(
            "Transaction date \"{date}\" is more than two days from when the email arrived."
        )));
    }

    let (amount, fee) = amount_and_fee(&field)?;

    let reference = required("reference no.")?;
    if reference.chars().count() > 255 {
        return Err(Rejection::Review("Reference number is too long.".to_owned()));
    }

    Ok(ParsedTransaction {
        kind,
        amount,
        fee,
        occurred_at,
        account_mask: account_mask(required("source of fund")?),
        counterparty: counterparty_of(&field),
        description: description_of(&field).unwrap_or_else(|| truncate(transfer_type)),
        reference: reference.to_owned(),
    })
}

// The helpers below are shared with `draft_mybca_transaction`, which reads the same emails leniently.

/// Transfers and VA payments say "Transfer Type", QRIS payments "Transaction Type" or "Type of Transaction".
pub(super) fn transfer_type_of<'a>(field: &impl Fn(&str) -> Option<&'a str>) -> Option<&'a str> {
    field("transfer type")
        .or(field("transaction type"))
        .or(field("type of transaction"))
}

/// Whether the money went to an account in the holder's own name, going by the "Hello NAME," greeting.
pub(super) fn sent_to_self<'a>(field: &impl Fn(&str) -> Option<&'a str>, pieces: &[String]) -> bool {
    field("beneficiary name")
        .zip(greeted_name(pieces))
        .is_some_and(|(beneficiary, holder)| beneficiary.eq_ignore_ascii_case(&holder))
}

/// MyBCA writes dates like `04 Dec 2026 05:38:45`, in WIB.
pub(super) fn read_date(date: &str) -> Option<Timestamp> {
    DateTime::strptime("%d %b %Y %H:%M:%S", date)
        .ok()
        .and_then(|at| to_wib_timestamp(at).ok())
}

pub(super) fn counterparty_of<'a>(field: &impl Fn(&str) -> Option<&'a str>) -> Option<String> {
    field("company/product name")
        .or(field("payment to"))
        .or(field("beneficiary name"))
        .or(field("name"))
        .map(truncate)
}

/// Top-ups repeat the holder's masked name as the description, which describes nothing.
pub(super) fn description_of<'a>(field: &impl Fn(&str) -> Option<&'a str>) -> Option<String> {
    field("description")
        .filter(|description| field("name").is_none_or(|name| !name.eq_ignore_ascii_case(description)))
        .or(field("remarks"))
        .map(truncate)
}

pub(super) fn is_wallet_top_up<'a>(field: &impl Fn(&str) -> Option<&'a str>) -> bool {
    field("company/product name")
        .and_then(|name| name.rsplit(" / ").next())
        .is_some_and(|product| WALLET_TOP_UPS.contains(&product.trim().to_lowercase().as_str()))
}

/// Only types seen in real emails are listed; anything else goes to review.
/// Money sent to an account in the holder's own name is a transfer, to anyone else an expense.
pub(super) fn kind_of(transfer_type: &str, to_self: bool, wallet_top_up: bool) -> Option<TransactionType> {
    let transfer_type = transfer_type.to_lowercase();
    match transfer_type.as_str() {
        "transfer to bca virtual account" => Some(transfer_or_expense(wallet_top_up)),
        "qris payment" => Some(TransactionType::Expense),
        "cardless - withdraw cash" => Some(TransactionType::Transfer),
        "transfer to bca account" | "qris transfer" => Some(transfer_or_expense(to_self)),
        // Other banks appear as "Transfer to BANK BRI" but also bare, like "Transfer to SEABANK".
        other if other.starts_with("transfer to ") => Some(transfer_or_expense(to_self)),
        _ => None,
    }
}

fn transfer_or_expense(to_self: bool) -> TransactionType {
    if to_self {
        TransactionType::Transfer
    } else {
        TransactionType::Expense
    }
}

/// VA payments give "Pay Amount" (bills "Bill Total") and "Total Payment", QRIS only "Total Payment",
/// transfers "Amount" (to a BCA account "Transfer Amount") and maybe "Fee" ("Admin Fee" on bills).
pub(super) fn amount_and_fee<'a>(field: &impl Fn(&str) -> Option<&'a str>) -> Result<(Decimal, Decimal), Rejection> {
    // Paying abroad, "Amount" is in the foreign currency and "Total Payment" is the rupiah charged.
    let charged = field("exchange rate").and(field("total payment"));
    let amount = charged
        .or(field("pay amount"))
        .or(field("bill total"))
        .or(field("amount"))
        .or(field("transfer amount"))
        .or(field("total payment"))
        .ok_or_else(|| Rejection::Review("Missing \"amount\".".to_owned()))
        .and_then(parse_idr)?;
    if amount <= Decimal::default() {
        return Err(Rejection::Review("Amount is zero.".to_owned()));
    }

    let fee = match (field("fee").or(field("admin fee")), field("total payment")) {
        (Some(fee), _) => parse_idr(fee)?,
        (None, Some(total)) => {
            let total = parse_idr(total)?;
            if total < amount {
                return Err(Rejection::Review(
                    "Total payment is less than the pay amount.".to_owned(),
                ));
            }
            total - amount.clone()
        }
        (None, None) => Decimal::default(),
    };
    Ok((amount, fee))
}

/// QRIS emails write the source as `TAHAPAN - 1234****56`, transfers as `1234xxxx56`; both mean the same account.
pub(super) fn account_mask(source_of_fund: &str) -> String {
    let number = source_of_fund.rsplit(" - ").next().unwrap_or(source_of_fund);
    number.trim().replace('*', "x").to_lowercase()
}

fn greeted_name(pieces: &[String]) -> Option<String> {
    pieces.iter().find_map(|piece| {
        let name = piece.strip_prefix("Hello ").or_else(|| piece.strip_prefix("Hi "))?;
        name.strip_suffix(',').map(|name| name.trim().to_owned())
    })
}

/// Accepts exactly `IDR 1,234.56`: grouped thousands and two decimals.
fn parse_idr(text: &str) -> Result<Decimal, Rejection> {
    let invalid = || Rejection::Review(format!("Unexpected amount \"{text}\"."));
    let number = text.strip_prefix("IDR ").ok_or_else(invalid)?.trim();
    let (whole, cents) = number.split_once('.').ok_or_else(invalid)?;

    let groups: Vec<&str> = whole.split(',').collect();
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let grouped = groups.iter().all(|group| digits(group))
        && groups[0].len() <= 3
        && groups[1..].iter().all(|group| group.len() == 3);
    if !grouped || cents.len() != 2 || !digits(cents) {
        return Err(invalid());
    }

    format!("{}.{cents}", groups.concat()).parse().map_err(|_| invalid())
}

pub(super) fn truncate(text: &str) -> String {
    text.chars().take(255).collect()
}

pub(super) fn read_fields(pieces: &[String]) -> HashMap<String, String> {
    // An empty value must not swallow the next label or a heading like "Note(s):".
    let is_label = |index: usize| {
        let piece = pieces[index].to_lowercase();
        let head = piece.split(':').next().unwrap_or_default().trim();
        LABELS.contains(&head)
            || piece.ends_with(':')
            || pieces.get(index + 1).is_some_and(|next| next.starts_with(':'))
    };

    let mut lines: Vec<String> = Vec::new();
    for (index, piece) in pieces.iter().enumerate() {
        match lines.last_mut() {
            Some(line) if piece.starts_with(':') || (line.ends_with(':') && !is_label(index)) => {
                line.push(' ');
                line.push_str(piece);
            }
            _ => lines.push(piece.clone()),
        }
    }

    let mut fields = HashMap::new();
    for line in lines {
        // MyBCA writes "-" for a field with no value, like `Fee : -`.
        if let Some((label, value)) = line.split_once(':')
            && collapse(value) != "-"
        {
            fields
                .entry(collapse(label).to_lowercase())
                .or_insert_with(|| collapse(value));
        }
    }
    fields
}

pub(super) fn text_pieces(body: &str) -> Vec<String> {
    if !body.contains('<') {
        return body.lines().map(collapse).filter(|line| !line.is_empty()).collect();
    }

    // In HTML a line break inside a text node is only wrapping, so tags alone separate pieces.
    let body = remove_element(&remove_element(body, "style"), "script");
    let mut pieces = Vec::new();
    let mut rest = body.as_str();
    while !rest.is_empty() {
        let (text, after) = match rest.find('<') {
            Some(start) => (
                &rest[..start],
                rest[start..].find('>').map_or("", |end| &rest[start + end + 1..]),
            ),
            None => (rest, ""),
        };
        pieces.push(collapse(&decode_entities(text)));
        rest = after;
    }
    pieces.retain(|piece| !piece.is_empty());
    pieces
}

fn remove_element(html: &str, tag: &str) -> String {
    let lower = html.to_lowercase();
    let (open, close) = (format!("<{tag}"), format!("</{tag}>"));
    let mut kept = String::with_capacity(html.len());
    let mut position = 0;
    while let Some(start) = lower[position..].find(&open).map(|found| position + found) {
        kept.push_str(&html[position..start]);
        position = lower[start..]
            .find(&close)
            .map_or(html.len(), |end| start + end + close.len());
    }
    kept.push_str(&html[position..]);
    kept
}

fn decode_entities(text: &str) -> String {
    let mut decoded = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        decoded.push_str(&rest[..start]);
        rest = &rest[start..];
        let entity = rest.find(';').filter(|end| *end <= 10).map(|end| &rest[1..end]);
        let character = entity.and_then(|name| match name {
            "nbsp" => Some(' '),
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => {
                let code = match name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
                    Some(hex) => u32::from_str_radix(hex, 16).ok(),
                    None => name.strip_prefix('#').and_then(|decimal| decimal.parse().ok()),
                };
                code.and_then(char::from_u32)
            }
        });
        match (entity, character) {
            (Some(name), Some(character)) => {
                decoded.push(character);
                rest = &rest[name.len() + 2..];
            }
            _ => {
                decoded.push('&');
                rest = &rest[1..];
            }
        }
    }
    decoded.push_str(rest);
    decoded
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
