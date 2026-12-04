<script lang="ts">
    import { t } from '@/lib/i18n';
    import Logo from '@/components/Logo.svelte';

    interface Props {
        error: {
            status: number;
            message: string;
        };
    }

    let { error }: Props = $props();
</script>

<main class="flex min-h-svh flex-col items-center justify-center gap-8 bg-background px-6">
    <Logo />
    <div class="flex items-center gap-4">
        <span class="border-r pr-4 font-mono text-lg font-medium">{error.status}</span>
        <p class="text-sm text-subtle">{error.message}</p>
    </div>
    <a href="/dashboard" class="text-sm text-stamp underline-offset-4 hover:underline">{t('error.back')}</a>
</main>
