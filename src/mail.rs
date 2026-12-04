use laravel::mail::Mailable;

/// Every account email is a button to a link that works for 5 minutes...
#[derive(Mailable)]
#[mail(subject = "{subject}", view = "mail.link")]
pub struct LinkEmail {
    pub subject: String,
    pub greeting: String,
    pub intro: String,
    pub button: String,
    pub url: String,
    pub outro: String,
}
