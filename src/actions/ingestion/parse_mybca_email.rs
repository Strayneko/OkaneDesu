use std::collections::HashMap;

use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::DateTime;

use crate::actions::transactions::to_wib_timestamp;
use crate::models::TransactionType;

pub const PARSER: &str = "mybca";
pub const PARSER_VERSION: i32 = 1;

const LABELS: [&str; 11] = [
    "status",
    "transaction date",
    "transfer type",
    "source of fund",
    "bca virtual account no.",
    "name",
    "company/product name",
    "pay amount",
    "total payment",
    "description",
    "reference no.",
];

#[derive(Debug, PartialEq)]
pub struct ParsedTransaction {
    pub kind: TransactionType,
    pub amount: Decimal,
    pub fee: Decimal,
    pub occurred_at: Timestamp,
    pub account_mask: String,
    pub counterparty: Option<String>,
    pub description: String,
    pub reference: String,
}

/// Why an email did not become a transaction.
#[derive(Debug, PartialEq)]
pub enum Rejection {
    /// Not a transaction to record, such as a failed one.
    Ignore(String),
    /// Possibly a transaction, but nothing is guessed: a person decides.
    Review(String),
}

/// Reads a MyBCA notification without relying on its HTML layout, only on `Label : Value` pairs.
pub fn parse_mybca_email(body: &str, received_at: Timestamp) -> Result<ParsedTransaction, Rejection> {
    let fields = read_fields(body);
    let field = |label: &str| fields.get(label).map(String::as_str).filter(|value| !value.is_empty());
    let required = |label: &str| field(label).ok_or_else(|| Rejection::Review(format!("Missing \"{label}\".")));

    let status = required("status")?;
    if !status.eq_ignore_ascii_case("successful") {
        return Err(Rejection::Ignore(format!("Transaction status is \"{status}\".")));
    }

    let transfer_type = required("transfer type")?;
    let kind = kind_of(transfer_type)
        .ok_or_else(|| Rejection::Review(format!("Unknown transfer type \"{transfer_type}\".")))?;

    let date = required("transaction date")?;
    let occurred_at = DateTime::strptime("%d %b %Y %H:%M:%S", date)
        .ok()
        .and_then(|at| to_wib_timestamp(at).ok())
        .ok_or_else(|| Rejection::Review(format!("Unreadable transaction date \"{date}\".")))?;
    if occurred_at < received_at - 24.hours() || occurred_at > received_at + 24.hours() {
        return Err(Rejection::Review(format!(
            "Transaction date \"{date}\" is more than a day from when the email arrived."
        )));
    }

    let amount = parse_idr(required("pay amount")?)?;
    let total = parse_idr(required("total payment")?)?;
    if amount <= Decimal::default() {
        return Err(Rejection::Review("Pay amount is zero.".to_owned()));
    }
    if total < amount {
        return Err(Rejection::Review(
            "Total payment is less than the pay amount.".to_owned(),
        ));
    }

    let reference = required("reference no.")?;
    if reference.chars().count() > 255 {
        return Err(Rejection::Review("Reference number is too long.".to_owned()));
    }

    Ok(ParsedTransaction {
        kind,
        fee: total - amount.clone(),
        amount,
        occurred_at,
        account_mask: required("source of fund")?.to_lowercase(),
        counterparty: field("company/product name").or(field("name")).map(truncate),
        description: truncate(field("description").unwrap_or(transfer_type)),
        reference: reference.to_owned(),
    })
}

/// Only types seen in real emails are listed; anything else goes to review.
fn kind_of(transfer_type: &str) -> Option<TransactionType> {
    match transfer_type.to_lowercase().as_str() {
        "transfer to bca virtual account" => Some(TransactionType::Expense),
        _ => None,
    }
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

fn truncate(text: &str) -> String {
    text.chars().take(255).collect()
}

/// Turns the body into text pieces, joins each label with its value, and returns lowercase label → value.
fn read_fields(body: &str) -> HashMap<String, String> {
    let pieces = text_pieces(body);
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
        if let Some((label, value)) = line.split_once(':') {
            fields
                .entry(collapse(label).to_lowercase())
                .or_insert_with(|| collapse(value));
        }
    }
    fields
}

/// The text between tags (or the lines of a plain-text body), with whitespace collapsed and entities decoded.
fn text_pieces(body: &str) -> Vec<String> {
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
