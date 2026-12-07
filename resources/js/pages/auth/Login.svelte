<script lang="ts">
    import { t } from '@/lib/i18n';
    import Trans from '@/components/Trans.svelte';
    import { Form, Link } from '@inertiajs/svelte';
    import { Button } from '@/components/ui/button';
    import { Checkbox } from '@/components/ui/checkbox';
    import { Input } from '@/components/ui/input';
    import { Label } from '@/components/ui/label';
    import AuthLayout from '@/layouts/AuthLayout.svelte';
</script>

<AuthLayout title={t('auth.login.title')} description={t('auth.login.description')}>
    <Form action="/login" method="post" resetOnError={['password']} class="flex flex-col gap-4">
        {#snippet children({ errors, processing })}
            <div class="grid gap-1.5">
                <Label for="email">{t('auth.email')}<span class="ml-0.5 text-muted-foreground" aria-hidden="true">*</span></Label>
                <Input id="email" name="email" type="email" autocomplete="email" required autofocus />
                {#if errors.email}<p class="text-xs text-negative">{errors.email}</p>{/if}
            </div>
            <div class="grid gap-1.5">
                <div class="flex items-center justify-between">
                    <Label for="password">{t('auth.password')}<span class="ml-0.5 text-muted-foreground" aria-hidden="true">*</span></Label>
                    <Link href="/forgot-password" class="text-sm text-stamp underline-offset-4 hover:underline">{t('auth.login.forgot_link')}</Link>
                </div>
                <Input id="password" name="password" type="password" autocomplete="current-password" required />
                {#if errors.password}<p class="text-xs text-negative">{errors.password}</p>{/if}
            </div>
            <div class="flex items-center gap-2">
                <Checkbox id="remember" name="remember" value="1" />
                <Label for="remember">{t('auth.login.remember')}</Label>
            </div>
            <Button type="submit" class="mt-2 w-full" disabled={processing}>{t('auth.login.submit')}</Button>
        {/snippet}
    </Form>

    {#snippet footer()}
        <Trans text={t('auth.login.new_here')}>
            {#snippet link()}<Link href="/register" class="text-stamp underline-offset-4 hover:underline">{t('auth.login.register_link')}</Link>{/snippet}
        </Trans>
    {/snippet}
</AuthLayout>
