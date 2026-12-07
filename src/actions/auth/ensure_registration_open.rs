use crate::config::services::Registrations;

pub fn ensure_registration_open() -> laravel::Result<()> {
    laravel::abort_if(!Registrations::open(), 403)
}
