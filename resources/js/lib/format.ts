const TIMEZONE = 'Asia/Jakarta';

export function money(amount: string | number, currency = 'IDR'): string {
    return new Intl.NumberFormat('id-ID', { style: 'currency', currency }).format(Number(amount));
}

export function dateTime(timestamp: string): string {
    return new Intl.DateTimeFormat('id-ID', { dateStyle: 'medium', timeStyle: 'short', timeZone: TIMEZONE }).format(
        new Date(timestamp),
    );
}

/** A `datetime-local` input value in WIB, which the server reads back as Asia/Jakarta. */
export function toLocalInput(timestamp: string | Date): string {
    // shortcut: WIB is a fixed UTC+7 with no DST; use Intl parts if other timezones are ever supported
    return new Date(new Date(timestamp).getTime() + 7 * 3600_000).toISOString().slice(0, 16);
}
