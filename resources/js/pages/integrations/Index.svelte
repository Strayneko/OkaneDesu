<script lang="ts">
    import { t } from '@/lib/i18n';
    import Trans from '@/components/Trans.svelte';
    import { Form, Link, page, router } from '@inertiajs/svelte';
    import CalendarClock from '@lucide/svelte/icons/calendar-clock';
    import ChevronRight from '@lucide/svelte/icons/chevron-right';
    import History from '@lucide/svelte/icons/history';
    import Landmark from '@lucide/svelte/icons/landmark';
    import Mail from '@lucide/svelte/icons/mail';
    import Plus from '@lucide/svelte/icons/plus';
    import RefreshCw from '@lucide/svelte/icons/refresh-cw';
    import DateRangePicker from '@/components/DateRangePicker.svelte';
    import EmptyState from '@/components/EmptyState.svelte';
    import Field from '@/components/Field.svelte';
    import Notice from '@/components/Notice.svelte';
    import PageHeader from '@/components/PageHeader.svelte';
    import Panel from '@/components/Panel.svelte';
    import Tag from '@/components/Tag.svelte';
    import { Button, buttonVariants } from '@/components/ui/button';
    import { Checkbox } from '@/components/ui/checkbox';
    import { Input } from '@/components/ui/input';
    import * as Dialog from '@/components/ui/dialog';
    import SelectInput from '@/components/SelectInput.svelte';
    import { Label } from '@/components/ui/label';
    import * as Table from '@/components/ui/table';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { ago, DATE_LOCALE, dateTime, TIMEZONE } from '@/lib/format';
    import { cn } from '@/lib/utils';
    import type { Bank, ImportPeriod, Integration, IntegrationSender, SharedProps, SyncRun } from '@/types';

    interface Props {
        integrations: Integration[];
        senders: IntegrationSender[];
        runs: SyncRun[];
        google_configured: boolean;
        banks: Bank[];
    }

    let { integrations, senders, runs, google_configured, banks }: Props = $props();

    const isDemo = $derived((page.props as unknown as SharedProps).is_demo);

    let editingBanks = $state<Integration | null>(null);
    let newBank = $state('');
    let newSender = $state('');
    const editingSenders = $derived(editingBanks ? sendersOf(editingBanks) : []);
    const missingSender = $derived(integrations.some((integration) => !sendersOf(integration).length));

    function sendersOf(integration: Integration): IntegrationSender[] {
        return senders.filter((sender) => sender.integration_id === integration.id);
    }

    function bankName(key: string): string {
        return banks.find((bank) => bank.key === key)?.name ?? key.toUpperCase();
    }

    function sendersLabel(integration: Integration): string {
        const names = [...new Set(sendersOf(integration).map((sender) => bankName(sender.bank)))];
        return names.length ? t('integrations.reads', { banks: names.join(', ') }) : t('integrations.no_bank');
    }

    function editBanks(integration: Integration) {
        pickBank(banks[0]?.key ?? '');
        editingBanks = integration;
    }

    function pickBank(key: string) {
        newBank = key;
        newSender = banks.find((bank) => bank.key === key)?.suggested_sender ?? '';
    }

    let disconnecting = $state<Integration | null>(null);
    let editingPeriod = $state<Integration | null>(null);
    let period = $state<ImportPeriod>('month');

    const periods: ImportPeriod[] = ['day', 'week', 'month', 'range'];

    const day = new Intl.DateTimeFormat(DATE_LOCALE, { day: 'numeric', month: 'short', year: 'numeric', timeZone: TIMEZONE });

    function periodLabel(integration: Integration): string {
        if (integration.import_period === 'range' && integration.import_from && integration.import_until) {
            const from = day.format(new Date(`${integration.import_from}T00:00:00+07:00`));
            const until = day.format(new Date(`${integration.import_until}T00:00:00+07:00`));
            return t('integrations.imports_range', { from, until });
        }
        return t(`integrations.imports.${integration.import_period}`);
    }

    function editPeriod(integration: Integration) {
        period = integration.import_period;
        editingPeriod = integration;
    }

    const integrationTone = { active: 'positive', revoked: 'negative', error: 'negative' } as const;
    const runTone = { running: 'stamp', succeeded: 'positive', failed: 'negative' } as const;

    function emailOf(run: SyncRun): string {
        return integrations.find((integration) => integration.id === run.integration_id)?.email ?? '';
    }

    function runUrl(run: SyncRun): string {
        return `/integrations/${run.integration_id}/sync-runs/${run.id}`;
    }

    function duration(run: SyncRun): string {
        if (!run.finished_at) return '—';
        const seconds = Math.round((Date.parse(run.finished_at) - Date.parse(run.started_at)) / 1000);
        return seconds < 60
            ? t('integrations.seconds', { seconds })
            : t('integrations.minutes', { minutes: Math.floor(seconds / 60), seconds: seconds % 60 });
    }
</script>

<AppLayout>
    <PageHeader guide="integrations" title={t('integrations.title')} description={t('integrations.description')}>
        {#snippet actions()}
            {#if isDemo}
                <Button variant={integrations.length ? 'outline' : 'default'} disabled data-tour="integrations.connect">
                    <Plus />{integrations.length ? t('integrations.connect_another') : t('common.connect_gmail')}
                </Button>
            {:else if google_configured}
                <a href="/integrations/gmail/connect" class={buttonVariants({ variant: integrations.length ? 'outline' : 'default' })} data-tour="integrations.connect">
                    <Plus />{integrations.length ? t('integrations.connect_another') : t('common.connect_gmail')}
                </a>
            {/if}
        {/snippet}
    </PageHeader>

    {#if isDemo}
        <Notice tone="warning">{t('integrations.demo')}</Notice>
    {/if}
    {#if !google_configured}
        <Notice tone="warning">
            <Trans text={t('integrations.not_configured')}>
                {#snippet id()}<code class="font-mono text-xs">GOOGLE_CLIENT_ID</code>{/snippet}
                {#snippet secret()}<code class="font-mono text-xs">GOOGLE_CLIENT_SECRET</code>{/snippet}
            </Trans>
        </Notice>
    {/if}
    {#if missingSender}
        <Notice tone="warning">
            <Trans text={t('integrations.missing_sender')}>
                {#snippet banks()}<span class="font-medium">{t('integrations.banks')}</span>{/snippet}
            </Trans>
        </Notice>
    {/if}

    <Panel title={t('integrations.connected')} flush>
        {#if integrations.length}
            <ul class="border-t">
                {#each integrations as integration (integration.id)}
                    <li class="flex flex-col gap-4 border-b px-5 py-4 last:border-b-0 sm:flex-row sm:items-center">
                        <div class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-muted text-muted-foreground">
                            <Mail class="size-4" />
                        </div>
                        <div class="flex min-w-0 flex-1 flex-col gap-1">
                            <div class="flex flex-wrap items-center gap-2">
                                <span class="truncate text-sm font-medium">{integration.email}</span>
                                <Tag tone={integrationTone[integration.status]} dot>{t(`enums.integration_status.${integration.status}`)}</Tag>
                            </div>
                            <span class="text-xs text-muted-foreground">
                                {integration.last_synced_at ? t('common.last_synced', { ago: ago(integration.last_synced_at) }) : t('common.not_synced')}
                                · {periodLabel(integration)}
                                · <span class={sendersOf(integration).length ? '' : 'text-negative'}>{sendersLabel(integration)}</span>
                            </span>
                            {#if integration.last_error}
                                <span class="text-xs text-negative">{integration.last_error}</span>
                            {/if}
                        </div>
                        <div class="flex gap-2">
                            {#if integration.status === 'active'}
                                <Button
                                    variant="outline"
                                    size="sm"
                                    disabled={isDemo}
                                    onclick={() => router.post(`/integrations/${integration.id}/sync-runs`, {}, { preserveScroll: true })}
                                    data-tour="integrations.sync"
                                >
                                    <RefreshCw />{t('integrations.sync_now')}
                                </Button>
                            {:else if isDemo}
                                <Button size="sm" disabled>{t('integrations.reconnect')}</Button>
                            {:else}
                                <a href="/integrations/gmail/connect" class={buttonVariants({ size: 'sm' })}>{t('integrations.reconnect')}</a>
                            {/if}
                            <Button variant="ghost" size="sm" class="text-subtle" disabled={isDemo} onclick={() => editPeriod(integration)} data-tour="integrations.period">
                                <CalendarClock />{t('integrations.import_period')}
                            </Button>
                            <Button variant="ghost" size="sm" class="text-subtle" disabled={isDemo} onclick={() => editBanks(integration)} data-tour="integrations.banks">
                                <Landmark />{t('integrations.banks')}
                            </Button>
                            <Button variant="ghost" size="sm" class="text-subtle" disabled={isDemo} onclick={() => (disconnecting = integration)}>{t('integrations.disconnect')}</Button>
                        </div>
                    </li>
                {/each}
            </ul>
        {:else}
            <EmptyState icon={Mail} title={t('integrations.empty_title')}>
                {t('integrations.empty_body')}
                {#snippet action()}
                    {#if isDemo}
                        <Button variant="outline" size="sm" disabled>{t('common.connect_gmail')}</Button>
                    {:else if google_configured}
                        <a href="/integrations/gmail/connect" class={buttonVariants({ variant: 'outline', size: 'sm' })}>{t('common.connect_gmail')}</a>
                    {/if}
                {/snippet}
            </EmptyState>
        {/if}
    </Panel>

    <Panel title={t('integrations.history.title')} description={t('integrations.history.description')} flush>
        {#if runs.length}
            <div class="border-t">
                <Table.Root>
                    <Table.Header>
                        <Table.Row class="hover:bg-transparent">
                            <Table.Head class="h-9 pl-5 text-xs font-normal text-muted-foreground">{t('integrations.history.started')}</Table.Head>
                            <Table.Head class="h-9 text-xs font-normal text-muted-foreground">{t('integrations.history.account')}</Table.Head>
                            <Table.Head class="h-9 text-xs font-normal text-muted-foreground">{t('integrations.history.kind')}</Table.Head>
                            <Table.Head class="h-9 text-xs font-normal text-muted-foreground">{t('common.status')}</Table.Head>
                            <Table.Head class="h-9 text-right text-xs font-normal text-muted-foreground">{t('integrations.history.took')}</Table.Head>
                            <Table.Head class="h-9 pr-5 text-right text-xs font-normal text-muted-foreground">{t('integrations.history.new_emails')}</Table.Head>
                        </Table.Row>
                    </Table.Header>
                    <Table.Body>
                        {#each runs as run (run.id)}
                            <!-- The link in the last cell is the keyboard path; clicking anywhere on the row is a shortcut for it. -->
                            <Table.Row class="cursor-pointer" onclick={(event) => !(event.target as Element).closest('a') && router.visit(runUrl(run))}>
                                <Table.Cell class="pl-5 text-subtle">{dateTime(run.started_at)}</Table.Cell>
                                <Table.Cell class="max-w-48 truncate">{emailOf(run)}</Table.Cell>
                                <Table.Cell class="text-subtle">
                                    <span class="flex items-center gap-2">
                                        {t(`enums.run_kind.${run.kind}`)}
                                        {#if run.scheduled}
                                            <Tag tone="neutral">{t('integrations.history.scheduled')}</Tag>
                                        {/if}
                                    </span>
                                </Table.Cell>
                                <Table.Cell>
                                    <Tag tone={runTone[run.status]} dot live={run.status === 'running'}>{t(`enums.run_status.${run.status}`)}</Tag>
                                    {#if run.error}
                                        <span class="mt-1 block max-w-xs truncate text-xs text-negative" title={run.error}>{run.error}</span>
                                    {/if}
                                </Table.Cell>
                                <Table.Cell class="text-right font-mono text-xs text-subtle tabular-nums">{duration(run)}</Table.Cell>
                                <Table.Cell class="pr-5 text-right">
                                    <Link
                                        href={runUrl(run)}
                                        class="inline-flex items-center gap-1 font-mono tabular-nums"
                                        aria-label={t('integrations.history.view', { count: run.messages_found })}
                                    >
                                        {run.messages_found}<ChevronRight class="size-3.5 text-muted-foreground" />
                                    </Link>
                                </Table.Cell>
                            </Table.Row>
                        {/each}
                    </Table.Body>
                </Table.Root>
            </div>
        {:else}
            <EmptyState icon={History} title={t('integrations.history.empty_title')}>{t('integrations.history.empty_body')}</EmptyState>
        {/if}
    </Panel>
</AppLayout>

<Dialog.Root open={editingPeriod !== null} onOpenChange={(open) => !open && (editingPeriod = null)}>
    <Dialog.Content>
        <Dialog.Header>
            <Dialog.Title>{t('integrations.import_period')}</Dialog.Title>
            <Dialog.Description>{t('integrations.period_dialog.description', { email: editingPeriod?.email ?? '' })}</Dialog.Description>
        </Dialog.Header>
        {#if editingPeriod}
            <Form
                action={`/integrations/${editingPeriod.id}`}
                method="patch"
                options={{ preserveScroll: true }}
                onSuccess={() => (editingPeriod = null)}
                class="flex flex-col gap-6"
            >
                {#snippet children({ errors, processing })}
                    <fieldset class="grid gap-2 sm:grid-cols-2">
                        <legend class="sr-only">{t('integrations.period_dialog.legend')}</legend>
                        {#each periods as option (option)}
                            <label
                                class={cn(
                                    'flex cursor-pointer items-start gap-2.5 rounded-lg border p-3 transition-colors duration-150 has-focus-visible:ring-2 has-focus-visible:ring-ring',
                                    period === option ? 'border-primary bg-primary/10' : 'hover:bg-muted/60',
                                )}
                            >
                                <input type="radio" name="import_period" value={option} bind:group={period} class="mt-0.5 accent-primary" />
                                <span class="flex flex-col gap-0.5">
                                    <span class="text-sm font-medium">{t(`integrations.periods.${option}.label`)}</span>
                                    <span class="text-xs text-muted-foreground">{t(`integrations.periods.${option}.hint`)}</span>
                                </span>
                            </label>
                        {/each}
                    </fieldset>
                    {#if errors.import_period}
                        <p class="-mt-4 text-xs text-negative">{errors.import_period}</p>
                    {/if}

                    {#if period === 'range'}
                        <div class="grid gap-1.5">
                            <span class="text-sm font-medium">{t('integrations.period_dialog.dates')}<span class="ml-0.5 text-muted-foreground" aria-hidden="true">*</span></span>
                            <DateRangePicker
                                from={editingPeriod?.import_from ?? null}
                                to={editingPeriod?.import_until ?? null}
                                fromName="import_from"
                                toName="import_until"
                            />
                            {#if errors.import_from || errors.import_until}
                                <p class="text-xs text-negative">{errors.import_from ?? errors.import_until}</p>
                            {:else}
                                <p class="text-xs text-muted-foreground">{t('integrations.period_dialog.inclusive')}</p>
                            {/if}
                        </div>
                    {/if}

                    <Dialog.Footer>
                        <Button variant="ghost" onclick={() => (editingPeriod = null)}>{t('common.cancel')}</Button>
                        <Button type="submit" disabled={processing}>{t('integrations.period_dialog.submit')}</Button>
                    </Dialog.Footer>
                {/snippet}
            </Form>
        {/if}
    </Dialog.Content>
</Dialog.Root>

<Dialog.Root open={editingBanks !== null} onOpenChange={(open) => !open && (editingBanks = null)}>
    <Dialog.Content>
        <Dialog.Header>
            <Dialog.Title>{t('integrations.banks')}</Dialog.Title>
            <Dialog.Description>{t('integrations.banks_dialog.description', { email: editingBanks?.email ?? '' })}</Dialog.Description>
        </Dialog.Header>
        {#if editingBanks}
            {#if editingSenders.length}
                <ul class="divide-y rounded-lg border">
                    {#each editingSenders as sender (sender.id)}
                        <li class="flex items-center gap-3 px-3 py-2">
                            <Tag tone="neutral">{bankName(sender.bank)}</Tag>
                            <span class="min-w-0 flex-1 truncate font-mono text-sm">{sender.sender}</span>
                            <Button
                                variant="ghost"
                                size="sm"
                                class="text-subtle"
                                onclick={() => router.delete(`/integrations/${sender.integration_id}/senders/${sender.id}`, { preserveScroll: true })}
                            >
                                {t('common.remove')}
                            </Button>
                        </li>
                    {/each}
                </ul>
            {:else}
                <p class="text-sm text-negative">{t('integrations.banks_dialog.none')}</p>
            {/if}

            <Form
                action={`/integrations/${editingBanks.id}/senders`}
                method="post"
                options={{ preserveScroll: true }}
                onSuccess={() => pickBank(newBank)}
                class="flex flex-col gap-6"
            >
                {#snippet children({ errors, processing })}
                    <div class="grid gap-4 sm:grid-cols-[10rem_1fr]">
                        <Field id="bank" label={t('common.bank')} required error={errors.bank}>
                            <SelectInput
                                id="bank"
                                name="bank"
                                value={newBank}
                                items={banks.map((bank) => ({ value: bank.key, label: bank.name }))}
                                onchange={pickBank}
                                class="w-full"
                            />
                        </Field>
                        <Field id="sender" label={t('integrations.banks_dialog.sender')} required error={errors.sender}>
                            <Input id="sender" name="sender" type="email" bind:value={newSender} required class="font-mono" />
                        </Field>
                    </div>
                    <Dialog.Footer>
                        <Button variant="ghost" onclick={() => (editingBanks = null)}>{t('common.done')}</Button>
                        <Button type="submit" disabled={processing}><Plus />{t('integrations.banks_dialog.submit')}</Button>
                    </Dialog.Footer>
                {/snippet}
            </Form>
        {/if}
    </Dialog.Content>
</Dialog.Root>

<Dialog.Root open={disconnecting !== null} onOpenChange={(open) => !open && (disconnecting = null)}>
    <Dialog.Content>
        <Dialog.Header>
            <Dialog.Title>{t('integrations.disconnect_dialog.title', { email: disconnecting?.email ?? '' })}</Dialog.Title>
            <Dialog.Description>{t('integrations.disconnect_dialog.description')}</Dialog.Description>
        </Dialog.Header>
        {#if disconnecting}
            <Form
                action={`/integrations/${disconnecting.id}`}
                method="delete"
                options={{ preserveScroll: true }}
                onSuccess={() => (disconnecting = null)}
                class="flex flex-col gap-6"
            >
                {#snippet children({ processing })}
                    <div class="flex items-start gap-2 rounded-lg border p-3">
                        <Checkbox id="delete_transactions" name="delete_transactions" value="1" class="mt-0.5" />
                        <Label for="delete_transactions" class="flex flex-col items-start gap-0.5 font-normal">
                            {t('integrations.disconnect_dialog.delete_transactions')}
                            <span class="text-xs text-muted-foreground">{t('integrations.disconnect_dialog.delete_transactions_hint')}</span>
                        </Label>
                    </div>
                    <Dialog.Footer>
                        <Button variant="ghost" onclick={() => (disconnecting = null)}>{t('common.cancel')}</Button>
                        <Button type="submit" variant="destructive" disabled={processing}>{t('integrations.disconnect')}</Button>
                    </Dialog.Footer>
                {/snippet}
            </Form>
        {/if}
    </Dialog.Content>
</Dialog.Root>
