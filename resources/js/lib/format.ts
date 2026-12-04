export const TIMEZONE = 'Asia/Jakarta';
const LOCALE = 'id-ID';
/** Dates and day names read in English; day-month order and 24-hour time stay as in Indonesia. */
export const DATE_LOCALE = 'en-GB';

export function money(amount: string | number, currency = 'IDR'): string {
    const digits = currency === 'IDR' ? 0 : 2;
    return new Intl.NumberFormat(LOCALE, {
        style: 'currency',
        currency,
        minimumFractionDigits: digits,
        maximumFractionDigits: digits,
    }).format(Number(amount));
}

export function dateTime(timestamp: string): string {
    return new Intl.DateTimeFormat(DATE_LOCALE, { dateStyle: 'medium', timeStyle: 'short', timeZone: TIMEZONE }).format(
        new Date(timestamp),
    );
}

/** "Thursday, 3 Dec 2026" — a day heading in WIB. */
export function dayLabel(timestamp: string): string {
    return new Intl.DateTimeFormat(DATE_LOCALE, {
        weekday: 'long',
        day: 'numeric',
        month: 'short',
        year: 'numeric',
        timeZone: TIMEZONE,
    }).format(new Date(timestamp));
}

/** A YYYY-MM-DD key for grouping by the WIB calendar day. */
export function dayKey(timestamp: string): string {
    return new Intl.DateTimeFormat('en-CA', { timeZone: TIMEZONE }).format(new Date(timestamp));
}

export function time(timestamp: string): string {
    return new Intl.DateTimeFormat(DATE_LOCALE, { timeStyle: 'short', timeZone: TIMEZONE }).format(new Date(timestamp));
}

/** "2 hours ago", falling back to a full date after a week. */
export function ago(timestamp: string): string {
    const seconds = (Date.now() - Date.parse(timestamp)) / 1000;
    const rtf = new Intl.RelativeTimeFormat('en', { numeric: 'auto' });
    if (seconds < 60) return 'just now';
    if (seconds < 3600) return rtf.format(-Math.round(seconds / 60), 'minute');
    if (seconds < 86_400) return rtf.format(-Math.round(seconds / 3600), 'hour');
    if (seconds < 7 * 86_400) return rtf.format(-Math.round(seconds / 86_400), 'day');
    return dateTime(timestamp);
}

/** A `datetime-local` input value in WIB, which the server reads back as Asia/Jakarta. */
export function toLocalInput(timestamp: string | Date): string {
    // shortcut: WIB is a fixed UTC+7 with no DST; use Intl parts if other timezones are ever supported
    return new Date(new Date(timestamp).getTime() + 7 * 3600_000).toISOString().slice(0, 16);
}
