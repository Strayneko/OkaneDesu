<script lang="ts">
    import { t } from '@/lib/i18n';
    import Trans from '@/components/Trans.svelte';
    import { Form, Link } from '@inertiajs/svelte';
    import { Button } from '@/components/ui/button';
    import { Input } from '@/components/ui/input';
    import { Label } from '@/components/ui/label';
    import Notice from '@/components/Notice.svelte';
    import AuthLayout from '@/layouts/AuthLayout.svelte';

    let { registration_open }: { registration_open: boolean } = $props();
</script>

<AuthLayout title={t('auth.register.title')} description={t('auth.register.description')}>
    {#if !registration_open}
        <Notice tone="warning">{t('auth.register.closed')}</Notice>
    {:else}
    <Form
        action="/register"
        method="post"
        resetOnError={['password', 'password_confirmation']}
        class="flex flex-col gap-4"
    >
        {#snippet children({ errors, processing })}
            <div class="grid gap-1.5">
                <Label for="name">{t('common.name')}<span class="ml-0.5 text-muted-foreground" aria-hidden="true">*</span></Label>
                <Input id="name" name="name" autocomplete="name" required autofocus />
                {#if errors.name}<p class="text-xs text-negative">{errors.name}</p>{/if}
            </div>
            <div class="grid gap-1.5">
                <Label for="email">{t('auth.email')}<span class="ml-0.5 text-muted-foreground" aria-hidden="true">*</span></Label>
                <Input id="email" name="email" type="email" autocomplete="email" required />
                {#if errors.email}<p class="text-xs text-negative">{errors.email}</p>{/if}
            </div>
            <div class="grid gap-1.5">
                <Label for="password">{t('auth.password')}<span class="ml-0.5 text-muted-foreground" aria-hidden="true">*</span></Label>
                <Input id="password" name="password" type="password" autocomplete="new-password" required />
                {#if errors.password}<p class="text-xs text-negative">{errors.password}</p>{/if}
            </div>
            <div class="grid gap-1.5">
                <Label for="password_confirmation">{t('auth.register.confirm_password')}<span class="ml-0.5 text-muted-foreground" aria-hidden="true">*</span></Label>
                <Input
                    id="password_confirmation"
                    name="password_confirmation"
                    type="password"
                    autocomplete="new-password"
                    required
                />
            </div>
            <Button type="submit" class="mt-2 w-full" disabled={processing}>{t('auth.register.submit')}</Button>
        {/snippet}
    </Form>
    {/if}

    {#snippet footer()}
        <Trans text={t('auth.register.have_account')}>
            {#snippet link()}<Link href="/login" class="text-stamp underline-offset-4 hover:underline">{t('auth.register.login_link')}</Link>{/snippet}
        </Trans>
    {/snippet}
</AuthLayout>
