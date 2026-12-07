use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions;
use crate::actions::error_reports::ErrorReport;

#[laravel::input]
#[validate(anyone)]
pub struct ClientError {
    #[validate(required, max_length(2000))]
    message: String,
    #[validate(max_length(10000))]
    stack: Option<String>,
    #[validate(required, max_length(2000))]
    path: String,
}

/// Receives an error the browser caught and forwards it to the error report channel.
pub async fn store(error: ValidRequest<ClientError>) -> laravel::Result<StatusCode> {
    let user_agent = error.request().header("user-agent").map(str::to_owned);
    actions::error_reports::send_error_report(ErrorReport {
        source: "Browser",
        message: error.message.clone(),
        path: Some(error.path.clone()),
        user_agent,
        stack: error.stack.clone(),
    })
    .await?;

    Ok(StatusCode::NO_CONTENT)
}
