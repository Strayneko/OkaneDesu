use crate::actions::ingestion::parse_mybca_email::{
    account_mask, amount_and_fee, counterparty_of, description_of, is_wallet_top_up, kind_of, read_date, read_fields,
    sent_to_self, text_pieces, transfer_type_of,
};
use crate::banks::TransactionDraft;

pub fn draft_mybca_transaction(body: &str) -> TransactionDraft {
    let pieces = text_pieces(body);
    let fields = read_fields(&pieces);
    let field = |label: &str| fields.get(label).map(String::as_str).filter(|value| !value.is_empty());

    let transfer_type = transfer_type_of(&field);
    let (amount, fee) = amount_and_fee(&field).ok().unzip();
    TransactionDraft {
        kind: transfer_type
            .and_then(|transfer_type| kind_of(transfer_type, sent_to_self(&field, &pieces), is_wallet_top_up(&field))),
        amount,
        fee,
        occurred_at: field("transaction date").and_then(read_date),
        account_mask: field("source of fund").map(account_mask),
        counterparty: counterparty_of(&field),
        description: description_of(&field).or(transfer_type.map(str::to_owned)),
    }
}
