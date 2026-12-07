import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/svelte';
import { reportBrowserErrors } from './lib/errorReporting';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#3f5fc8',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}

if (typeof window !== 'undefined') reportBrowserErrors();
