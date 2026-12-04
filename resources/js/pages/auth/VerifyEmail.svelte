<script lang="ts">
    import { t } from '@/lib/i18n';
    import Trans from '@/components/Trans.svelte';
    import { Form, Link } from '@inertiajs/svelte';
    import CountdownButton from '@/components/CountdownButton.svelte';
    import AuthLayout from '@/layouts/AuthLayout.svelte';

    let { email }: { email: string } = $props();
</script>

<AuthLayout title={t('auth.verify.title')} description={t('auth.verify.description', { email })}>
    <Form action="/verify-email" method="post">
        {#snippet children({ processing })}
            <CountdownButton label={t('auth.verify.resend')} class="w-full" {processing} />
        {/snippet}
    </Form>

    {#snippet footer()}
        <Trans text={t('auth.verify.wrong_account')}>
            {#snippet link()}<Link href="/logout" method="post" as="button" class="text-stamp underline-offset-4 hover:underline">{t('auth.verify.logout_link')}</Link>{/snippet}
        </Trans>
    {/snippet}
</AuthLayout>
