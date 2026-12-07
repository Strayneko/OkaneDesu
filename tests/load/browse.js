// k6 load test: logged-in users browsing OkaneDesu. Read-only apart from the session rows logins create.
// Run: k6 run tests/load/browse.js  (see README "Load testing" for options)
import { check, fail, group, sleep } from 'k6';
import http from 'k6/http';

const BASE_URL = (__ENV.BASE_URL || 'http://localhost:8000').replace(/\/$/, '');
const EMAIL = __ENV.EMAIL || 'test@example.test';
const PASSWORD = __ENV.PASSWORD || 'test';
const VUS = Number(__ENV.VUS || 20);
const DURATION = __ENV.DURATION || '1m';

export const options = {
    scenarios: {
        browse: {
            executor: 'ramping-vus',
            stages: [
                { duration: '30s', target: VUS },
                { duration: DURATION, target: VUS },
                { duration: '15s', target: 0 },
            ],
        },
    },
    thresholds: {
        http_req_failed: ['rate<0.01'],
        http_req_duration: ['p(95)<500'],
        checks: ['rate>0.99'],
    },
};

const PAGES = [
    ['dashboard', '/dashboard'],
    ['dashboard month', '/dashboard?period=month'],
    ['transactions', '/transactions'],
    ['transactions search', '/transactions?search=gojek'],
    ['transactions money out', '/transactions?kind=expense'],
    ['accounts', '/financial-accounts'],
    ['budgets', '/budgets'],
    ['categories', '/categories'],
    ['rules', '/transaction-rules'],
    ['email review', '/email-messages'],
    ['gmail sync', '/integrations'],
    ['settings', '/settings'],
];

// k6 keeps module state per virtual user, so each one logs in once and reuses its session cookie.
let loggedIn = false;

export default function () {
    if (!loggedIn) {
        logIn();
        loggedIn = true;
    }

    group('browse', () => {
        for (const [name, path] of shuffled(PAGES).slice(0, 5)) {
            const res = http.get(`${BASE_URL}${path}`, { tags: { name } });
            check(res, {
                [`${name} is 200`]: (r) => r.status === 200,
                [`${name} stays logged in`]: (r) => !r.url.includes('/login'),
            });
            sleep(1 + Math.random() * 2);
        }
    });
}

function logIn() {
    http.get(`${BASE_URL}/login`, { tags: { name: 'login page' } });
    const xsrf = http.cookieJar().cookiesForURL(BASE_URL)['XSRF-TOKEN'];
    if (!xsrf) fail('GET /login set no XSRF-TOKEN cookie');

    const res = http.post(
        `${BASE_URL}/login`,
        { email: EMAIL, password: PASSWORD },
        { headers: { 'X-XSRF-TOKEN': decodeURIComponent(xsrf[0]) }, tags: { name: 'log in' } },
    );
    if (!check(res, { 'log in lands on the dashboard': (r) => r.url.endsWith('/dashboard') })) {
        fail(`log in as ${EMAIL} failed with ${res.status} at ${res.url}; seed the database or set EMAIL and PASSWORD`);
    }
}

function shuffled(items) {
    return [...items].sort(() => Math.random() - 0.5);
}
