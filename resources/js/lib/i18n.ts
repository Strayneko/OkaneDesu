import messages from '@/lang/en.json';

// To translate the app, copy lang/en.json to another file (e.g. id.json), translate it, and import that one above.

export { messages };

type Plural = { one: string; other: string };
type Keys<T, Prefix extends string = ''> = {
    [K in keyof T & string]: T[K] extends string | Plural ? `${Prefix}${K}` : Keys<T[K], `${Prefix}${K}.`>;
}[keyof T & string];

export type MessageKey = Keys<typeof messages>;
type Params = Record<string, string | number>;

export const LANGUAGE = messages.meta.locale;
/** en-GB reads English with Indonesian day-month order and 24-hour time. */
export const DATE_LOCALE = messages.meta.date_locale;
const plurals = new Intl.PluralRules(LANGUAGE);

/** The message at `key` with `{name}` placeholders filled from `params`. Unfilled placeholders are left for `<Trans>`. */
export function t(key: MessageKey, params: Params = {}): string {
    let message: unknown = key
        .split('.')
        .reduce<unknown>((node, part) => (node as Record<string, unknown>)?.[part], messages);
    if (message && typeof message === 'object') {
        const forms = message as Plural & Record<string, string>;
        message = forms[plurals.select(Number(params.count))] ?? forms.other;
    }
    if (typeof message !== 'string') return key;
    return message.replace(/\{(\w+)\}/g, (placeholder, name: string) =>
        name in params ? String(params[name]) : placeholder,
    );
}
