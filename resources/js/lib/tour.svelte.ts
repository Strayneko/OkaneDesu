import { messages } from '@/lib/i18n';
import type { User } from '@/types';

export type GuideKey = keyof typeof messages.guides;

export interface TourStep {
    /** The path the step shows on; the tour opens it first */
    page: string;
    /** An element's `data-tour` token to highlight. Without one, or when it isn't on screen, the card sits centred. */
    target?: string;
    heading: string;
    body: string;
}

/** The pages the first-run tour walks through, each with the guide that explains it. */
const APP_TOUR: { intro: keyof typeof messages.tutorial.steps; page: string; guide?: GuideKey }[] = [
    { intro: 'dashboard', page: '/dashboard' },
    { intro: 'accounts', page: '/financial-accounts', guide: 'accounts' },
    { intro: 'gmail', page: '/integrations', guide: 'integrations' },
    { intro: 'categories', page: '/categories', guide: 'categories' },
    { intro: 'rules', page: '/transaction-rules', guide: 'rules' },
    { intro: 'email_review', page: '/email-messages', guide: 'email_review' },
    { intro: 'transactions', page: '/transactions', guide: 'transactions' },
];

/** The shared demo login can't keep this on the account, so each visitor's browser remembers it instead. */
const DEMO_SEEN = 'tutorial-seen';

export const tour = $state({ steps: [] as TourStep[], index: 0, kind: 'app' as 'app' | 'page' });

/** Set when the tour ends here, so a page opened before the server has saved it doesn't start it again. */
let completed = false;

function guideSteps(guide: GuideKey, page: string, heading: string): TourStep[] {
    return Object.entries(messages.guides[guide].steps).map(([key, body]) => ({
        page,
        target: `${guide}.${key}`,
        heading,
        body,
    }));
}

export function startAppTour() {
    tour.steps = APP_TOUR.flatMap(({ intro, page, guide }) => {
        const { title, body } = messages.tutorial.steps[intro];
        return [
            { page, target: `nav:${page}`, heading: title, body },
            ...(guide ? guideSteps(guide, page, title) : []),
        ];
    });
    tour.index = 0;
    tour.kind = 'app';
}

/** Walks through one page's guide without leaving it. */
export function startPageTour(guide: GuideKey, heading: string) {
    tour.steps = [
        { page: location.pathname, heading, body: messages.guides[guide].summary },
        ...guideSteps(guide, location.pathname, heading),
    ];
    tour.index = 0;
    tour.kind = 'page';
}

/** Opens the tour for someone who hasn't finished or skipped it yet. */
export function startTourIfNew(user: User, isDemo: boolean) {
    if (completed || tour.steps.length) return;
    if (isDemo ? readDemoSeen() : user.tour_completed_at) return;
    startAppTour();
}

/** Skipping or finishing the full tour stops it opening on its own; a page's guide doesn't count. */
export function closeTour(isDemo: boolean) {
    const finishedApp = tour.kind === 'app';
    tour.steps = [];
    tour.index = 0;
    if (!finishedApp || completed) return;

    completed = true;
    if (isDemo) {
        try {
            localStorage.setItem(DEMO_SEEN, '1');
        } catch {
            // Blocked storage just means the demo shows the tour again next time.
        }
        return;
    }
    const xsrf = decodeURIComponent(document.cookie.match(/(?:^|; )XSRF-TOKEN=([^;]*)/)?.[1] ?? '');
    // If this fails the tour opens again on the next visit, which is harmless.
    void fetch('/tour-completions', {
        method: 'POST',
        headers: { Accept: 'application/json', 'X-XSRF-TOKEN': xsrf },
    }).catch(() => {});
}

function readDemoSeen(): boolean {
    try {
        return Boolean(localStorage.getItem(DEMO_SEEN));
    } catch {
        return false;
    }
}
