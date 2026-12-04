import { router } from '@inertiajs/svelte';

const pages = {
    dashboard: /^\/dashboard$/,
    transactions: /^\/transactions$/,
    transaction_form: /^\/transactions\/(create|\d+\/edit)$/,
    accounts: /^\/financial-accounts$/,
    account_form: /^\/financial-accounts\/(create|\d+\/edit)$/,
    budgets: /^\/budgets$/,
    budget_form: /^\/budgets\/(create|\d+\/edit)$/,
    categories: /^\/categories$/,
    rules: /^\/transaction-rules$/,
    email_review: /^\/email-messages$/,
    integrations: /^\/integrations$/,
    sync_run: /^\/integrations\/\d+\/sync-runs\/\d+$/,
    settings: /^\/settings$/,
};

export type SkeletonPage = keyof typeof pages;

/** The page whose skeleton shows while a visit to it is on its way, or null. */
export const navigation = $state<{ page: SkeletonPage | null }>({ page: null });

function skeletonFor(path: string): SkeletonPage | null {
    return (Object.keys(pages) as SkeletonPage[]).find((key) => pages[key].test(path)) ?? null;
}

let timer: ReturnType<typeof setTimeout> | undefined;

if (typeof window !== 'undefined') {
    router.on('start', (event) => {
        const { url, method, prefetch } = event.detail.visit;
        // Filters and pagination stay on the same path and keep the page in place.
        if (method !== 'get' || prefetch || url.pathname === window.location.pathname) return;
        // Fast responses swap straight to the page instead of flashing a skeleton.
        timer = setTimeout(() => (navigation.page = skeletonFor(url.pathname)), 150);
    });
    router.on('finish', () => {
        clearTimeout(timer);
        navigation.page = null;
    });
}
