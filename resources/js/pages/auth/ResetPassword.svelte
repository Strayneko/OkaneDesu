<script lang="ts">
    import { t } from '@/lib/i18n';
    import Trans from '@/components/Trans.svelte';
    import { Form, Link } from '@inertiajs/svelte';
    import { Button } from '@/components/ui/button';
    import { Input } from '@/components/ui/input';
    import { Label } from '@/components/ui/label';
    import AuthLayout from '@/layouts/AuthLayout.svelte';

    let { token, email }: { token: string; email: string } = $props();
</script>

<AuthLayout title={t('auth.reset.title')} description={t('auth.reset.description')}>
    <Form action="/reset-password" method="post" resetOnError={['password', 'password_confirmation']} class="flex flex-col gap-4">
        {#snippet children({ errors, processing })}
            <input type="hidden" name="token" value={token} />
            <div class="grid gap-1.5">
                <Label for="email">{t('auth.email')}<span class="ml-0.5 text-muted-foreground" aria-hidden="true">*</span></Label>
                <Input id="email" name="email" type="email" value={email} autocomplete="username" readonly required />
                {#if errors.email}<p class="text-xs text-negative">{errors.email}</p>{/if}
            </div>
            <div class="grid gap-1.5">
                <Label for="password">{t('auth.reset.new')}<span class="ml-0.5 text-muted-foreground" aria-hidden="true">*</span></Label>
                <Input id="password" name="password" type="password" autocomplete="new-password" required autofocus />
                {#if errors.password}<p class="text-xs text-negative">{errors.password}</p>{/if}
            </div>
            <div class="grid gap-1.5">
                <Label for="password_confirmation">{t('auth.reset.confirm')}<span class="ml-0.5 text-muted-foreground" aria-hidden="true">*</span></Label>
                <Input id="password_confirmation" name="password_confirmation" type="password" autocomplete="new-password" required />
            </div>
            <Button type="submit" class="mt-2 w-full" disabled={processing}>{t('auth.reset.submit')}</Button>
        {/snippet}
    </Form>

    {#snippet footer()}
        <Trans text={t('auth.reset.back')}>
            {#snippet link()}<Link href="/login" class="text-stamp underline-offset-4 hover:underline">{t('auth.reset.login_link')}</Link>{/snippet}
        </Trans>
    {/snippet}
</AuthLayout>
