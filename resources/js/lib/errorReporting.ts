const MAX_REPORTS_PER_PAGE = 5;
let sent = 0;

function report(error: unknown, fallbackMessage: string): void {
    if (sent >= MAX_REPORTS_PER_PAGE) return;
    sent++;

    const message = error instanceof Error ? error.message : typeof error === 'string' ? error : fallbackMessage;
    const stack = error instanceof Error ? error.stack : undefined;
    const xsrf = decodeURIComponent(document.cookie.match(/(?:^|; )XSRF-TOKEN=([^;]*)/)?.[1] ?? '');

    void fetch('/client-errors', {
        method: 'POST',
        headers: { Accept: 'application/json', 'Content-Type': 'application/json', 'X-XSRF-TOKEN': xsrf },
        body: JSON.stringify({
            message: (message || fallbackMessage).slice(0, 2000),
            stack: stack?.slice(0, 10000),
            path: (window.location.pathname + window.location.search).slice(0, 2000),
        }),
        keepalive: true,
    }).catch(() => {});
}

export function reportBrowserErrors(): void {
    window.addEventListener('error', (event) => report(event.error ?? event.message, 'Script error'));
    window.addEventListener('unhandledrejection', (event) => report(event.reason, 'Unhandled promise rejection'));
}
