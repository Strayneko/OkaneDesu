use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::actions::error_reports::{ErrorReport, send_error_report};
use crate::http::middleware::{HandleInertiaRequests, remember_request_for_error_reports};
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_errors(|errors, _| {
            errors.report_all(|error| {
                let report = ErrorReport {
                    source: "Server",
                    message: error.to_string(),
                    path: laravel::context::get_hidden("error_report.path"),
                    user_agent: laravel::context::get_hidden("error_report.user_agent"),
                    stack: Some(stack_trace(error)),
                };

                // Logged rather than reported, so a failing webhook can't report itself in a loop...
                laravel::task::spawn(async move {
                    if let Err(failure) = send_error_report(report).await {
                        tracing::warn!(error = %failure, "the error report couldn't be sent to Discord");
                    }
                });
            });
        })
        .with_middleware(|middleware, _| {
            // Coolify's proxy reaches the app over a private Docker network; behind a CDN, add the CDN's ranges too.
            middleware.trust_proxies(["10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16"]);
            middleware.append(remember_request_for_error_reports);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

/// The backtrace when `RUST_BACKTRACE` is set, otherwise the chain of causes and where the error began.
fn stack_trace(error: &laravel::Error) -> String {
    if let Some(backtrace) = error.backtrace() {
        return backtrace.to_string();
    }

    let causes = error
        .chain()
        .map(|cause| cause.to_string())
        .collect::<Vec<_>>()
        .join("\ncaused by: ");

    match error.location() {
        Some(location) => format!("{causes}\nat {location}"),
        None => causes,
    }
}
