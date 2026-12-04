<script lang="ts">
    import { t } from '@/lib/i18n';
    import { Form, page } from '@inertiajs/svelte';
    import CountdownButton from '@/components/CountdownButton.svelte';
    import Field from '@/components/Field.svelte';
    import PageHeader from '@/components/PageHeader.svelte';
    import Panel from '@/components/Panel.svelte';
    import { Button } from '@/components/ui/button';
    import { Input } from '@/components/ui/input';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import type { SharedProps } from '@/types';

    const user = $derived((page.props as unknown as SharedProps).auth.user);
</script>

<AppLayout>
    <PageHeader guide="settings" title={t('settings.title')} description={t('settings.description')} />

    <div class="flex max-w-2xl flex-col gap-6">
        <Panel title={t('settings.profile.title')} description={t('settings.profile.description', { email: user?.email ?? '' })}>
            <Form action="/settings/profile" method="put" class="flex flex-col gap-4">
                {#snippet children({ errors, processing })}
                    <Field id="name" label={t('common.name')} error={errors.name} required>
                        <Input id="name" name="name" value={user?.name ?? ''} autocomplete="name" maxlength={255} required />
                    </Field>
                    <div>
                        <Button type="submit" disabled={processing}>{t('settings.profile.submit')}</Button>
                    </div>
                {/snippet}
            </Form>
        </Panel>

        <Panel title={t('settings.password.title')} description={t('settings.password.description')}>
            <Form action="/settings/password" method="put" resetOnSuccess class="flex flex-col gap-4">
                {#snippet children({ errors, processing })}
                    <Field id="current_password" label={t('settings.password.current')} error={errors.current_password} required>
                        <Input id="current_password" name="current_password" type="password" autocomplete="current-password" required />
                    </Field>
                    <div class="grid gap-4 sm:grid-cols-2">
                        <Field id="password" label={t('settings.password.new')} error={errors.password} required>
                            <Input id="password" name="password" type="password" autocomplete="new-password" required />
                        </Field>
                        <Field id="password_confirmation" label={t('settings.password.confirm')} error={errors.password_confirmation} required>
                            <Input id="password_confirmation" name="password_confirmation" type="password" autocomplete="new-password" required />
                        </Field>
                    </div>
                    <div>
                        <CountdownButton label={t('settings.password.submit')} {processing} />
                    </div>
                {/snippet}
            </Form>
        </Panel>
    </div>
</AppLayout>
