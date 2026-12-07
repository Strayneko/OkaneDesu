<script lang="ts">
    import { t } from '@/lib/i18n';
    import Trans from '@/components/Trans.svelte';
    import { Form, Link } from '@inertiajs/svelte';
    import { Input } from '@/components/ui/input';
    import { Label } from '@/components/ui/label';
    import CountdownButton from '@/components/CountdownButton.svelte';
    import AuthLayout from '@/layouts/AuthLayout.svelte';
</script>

<AuthLayout title={t('auth.forgot.title')} description={t('auth.forgot.description')}>
    <Form action="/forgot-password" method="post" class="flex flex-col gap-4">
        {#snippet children({ errors, processing })}
            <div class="grid gap-1.5">
                <Label for="email">{t('auth.email')}<span class="ml-0.5 text-muted-foreground" aria-hidden="true">*</span></Label>
                <Input id="email" name="email" type="email" autocomplete="email" required autofocus />
                {#if errors.email}<p class="text-xs text-negative">{errors.email}</p>{/if}
            </div>
            <CountdownButton label={t('auth.forgot.submit')} class="mt-2 w-full" {processing} />
        {/snippet}
    </Form>

    {#snippet footer()}
        <Trans text={t('auth.forgot.remembered')}>
            {#snippet link()}<Link href="/login" class="text-stamp underline-offset-4 hover:underline">{t('auth.forgot.login_link')}</Link>{/snippet}
        </Trans>
    {/snippet}
</AuthLayout>
