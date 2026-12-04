<script lang="ts">
    import { Form, Link, router } from '@inertiajs/svelte';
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
    import * as NativeSelect from '@/components/ui/native-select';
    import { Label } from '@/components/ui/label';
    import * as Table from '@/components/ui/table';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { ago, DATE_LOCALE, dateTime, TIMEZONE } from '@/lib/format';
    import { cn } from '@/lib/utils';
    import type { Bank, ImportPeriod, Integration, IntegrationSender, SyncRun } from '@/types';

    interface Props {
        integrations: Integration[];
        senders: IntegrationSender[];
        runs: SyncRun[];
        google_configured: boolean;
        banks: Bank[];
    }

    let { integrations, senders, runs, google_configured, banks }: Props = $props();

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
        return names.length ? `Reads ${names.join(', ')}` : 'No bank set';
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

    const periods: { value: ImportPeriod; label: string; hint: string }[] = [
        { value: 'day', label: 'Last day', hint: 'The past 24 hours' },
        { value: 'week', label: 'Last 7 days', hint: 'The past week' },
        { value: 'month', label: 'Last 30 days', hint: 'The past month' },
        { value: 'range', label: 'Date range', hint: 'Pick the first and last day' },
    ];

    const day = new Intl.DateTimeFormat(DATE_LOCALE, { day: 'numeric', month: 'short', year: 'numeric', timeZone: TIMEZONE });

    function periodLabel(integration: Integration): string {
        if (integration.import_period === 'range' && integration.import_from && integration.import_until) {
            const from = day.format(new Date(`${integration.import_from}T00:00:00+07:00`));
            const until = day.format(new Date(`${integration.import_until}T00:00:00+07:00`));
            return `Imports ${from} – ${until}`;
        }
        const label = periods.find((option) => option.value === integration.import_period)?.label ?? '';
        return `Imports the ${label.toLowerCase()}`;
    }

    function editPeriod(integration: Integration) {
        period = integration.import_period;
        editingPeriod = integration;
    }

    const integrationTone = { active: 'positive', revoked: 'negative', error: 'negative' } as const;
    const integrationLabel = { active: 'Connected', revoked: 'Access revoked', error: 'Sync error' } as const;
    const runTone = { running: 'stamp', succeeded: 'positive', failed: 'negative' } as const;
    const runLabel = { running: 'Running', succeeded: 'Done', failed: 'Failed' } as const;
    const kindLabel = { initial: 'Import', incremental: 'New emails', resync: 'Full resync' } as const;

    function emailOf(run: SyncRun): string {
        return integrations.find((integration) => integration.id === run.integration_id)?.email ?? '';
    }

    function runUrl(run: SyncRun): string {
        return `/integrations/${run.integration_id}/sync-runs/${run.id}`;
    }

    function duration(run: SyncRun): string {
        if (!run.finished_at) return '—';
        const seconds = Math.round((Date.parse(run.finished_at) - Date.parse(run.started_at)) / 1000);
        return seconds < 60 ? `${seconds}s` : `${Math.floor(seconds / 60)}m ${seconds % 60}s`;
    }
</script>

<AppLayout>
    <PageHeader title="Gmail sync" description="OkaneDesu reads bank notification emails from Gmail with read-only access and records them as transactions.">
        {#snippet actions()}
            {#if google_configured}
                <a href="/integrations/gmail/connect" class={buttonVariants({ variant: integrations.length ? 'outline' : 'default' })}>
                    <Plus />{integrations.length ? 'Connect another account' : 'Connect Gmail'}
                </a>
            {/if}
        {/snippet}
    </PageHeader>

    {#if !google_configured}
        <Notice tone="warning">
            Gmail can't be connected yet. Set <code class="font-mono text-xs">GOOGLE_CLIENT_ID</code> and
            <code class="font-mono text-xs">GOOGLE_CLIENT_SECRET</code> in the server environment.
        </Notice>
    {/if}
    {#if missingSender}
        <Notice tone="warning">
            Some accounts don't know which emails to import. Add a bank to each one with <span class="font-medium">Banks</span>.
        </Notice>
    {/if}

    <Panel title="Connected accounts" flush>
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
                                <Tag tone={integrationTone[integration.status]} dot>{integrationLabel[integration.status]}</Tag>
                            </div>
                            <span class="text-xs text-muted-foreground">
                                {integration.last_synced_at ? `Last synced ${ago(integration.last_synced_at)}` : 'Not synced yet'}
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
                                    onclick={() => router.post(`/integrations/${integration.id}/sync-runs`, {}, { preserveScroll: true })}
                                >
                                    <RefreshCw />Sync now
                                </Button>
                            {:else}
                                <a href="/integrations/gmail/connect" class={buttonVariants({ size: 'sm' })}>Reconnect</a>
                            {/if}
                            <Button variant="ghost" size="sm" class="text-subtle" onclick={() => editPeriod(integration)}>
                                <CalendarClock />Import period
                            </Button>
                            <Button variant="ghost" size="sm" class="text-subtle" onclick={() => editBanks(integration)}>
                                <Landmark />Banks
                            </Button>
                            <Button variant="ghost" size="sm" class="text-subtle" onclick={() => (disconnecting = integration)}>Disconnect</Button>
                        </div>
                    </li>
                {/each}
            </ul>
        {:else}
            <EmptyState icon={Mail} title="No Gmail account connected">
                Connect the inbox that receives your bank notifications.
                {#snippet action()}
                    {#if google_configured}
                        <a href="/integrations/gmail/connect" class={buttonVariants({ variant: 'outline', size: 'sm' })}>Connect Gmail</a>
                    {/if}
                {/snippet}
            </EmptyState>
        {/if}
    </Panel>

    <Panel title="Sync history" description="The last syncs, newest first" flush>
        {#if runs.length}
            <div class="border-t">
                <Table.Root>
                    <Table.Header>
                        <Table.Row class="hover:bg-transparent">
                            <Table.Head class="h-9 pl-5 text-xs font-normal text-muted-foreground">Started</Table.Head>
                            <Table.Head class="h-9 text-xs font-normal text-muted-foreground">Account</Table.Head>
                            <Table.Head class="h-9 text-xs font-normal text-muted-foreground">Kind</Table.Head>
                            <Table.Head class="h-9 text-xs font-normal text-muted-foreground">Status</Table.Head>
                            <Table.Head class="h-9 text-right text-xs font-normal text-muted-foreground">Took</Table.Head>
                            <Table.Head class="h-9 pr-5 text-right text-xs font-normal text-muted-foreground">New emails</Table.Head>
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
                                        {kindLabel[run.kind]}
                                        {#if run.scheduled}
                                            <Tag tone="neutral">Scheduled</Tag>
                                        {/if}
                                    </span>
                                </Table.Cell>
                                <Table.Cell>
                                    <Tag tone={runTone[run.status]} dot live={run.status === 'running'}>{runLabel[run.status]}</Tag>
                                    {#if run.error}
                                        <span class="mt-1 block max-w-xs truncate text-xs text-negative" title={run.error}>{run.error}</span>
                                    {/if}
                                </Table.Cell>
                                <Table.Cell class="text-right font-mono text-xs text-subtle tabular-nums">{duration(run)}</Table.Cell>
                                <Table.Cell class="pr-5 text-right">
                                    <Link
                                        href={runUrl(run)}
                                        class="inline-flex items-center gap-1 font-mono tabular-nums"
                                        aria-label="View the {run.messages_found} emails from this sync"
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
            <EmptyState icon={History} title="No syncs yet">Syncs run every day at midnight once Gmail is connected, or when you press Sync now.</EmptyState>
        {/if}
    </Panel>
</AppLayout>

<Dialog.Root open={editingPeriod !== null} onOpenChange={(open) => !open && (editingPeriod = null)}>
    <Dialog.Content>
        <Dialog.Header>
            <Dialog.Title>Import period</Dialog.Title>
            <Dialog.Description>
                How far back OkaneDesu looks in {editingPeriod?.email}. Saving imports that period now. Emails already imported are skipped,
                and new ones keep arriving with the daily sync.
            </Dialog.Description>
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
                        <legend class="sr-only">Period</legend>
                        {#each periods as option (option.value)}
                            <label
                                class={cn(
                                    'flex cursor-pointer items-start gap-2.5 rounded-lg border p-3 transition-colors duration-150 has-focus-visible:ring-2 has-focus-visible:ring-ring',
                                    period === option.value ? 'border-primary bg-primary/10' : 'hover:bg-muted/60',
                                )}
                            >
                                <input type="radio" name="import_period" value={option.value} bind:group={period} class="mt-0.5 accent-primary" />
                                <span class="flex flex-col gap-0.5">
                                    <span class="text-sm font-medium">{option.label}</span>
                                    <span class="text-xs text-muted-foreground">{option.hint}</span>
                                </span>
                            </label>
                        {/each}
                    </fieldset>
                    {#if errors.import_period}
                        <p class="-mt-4 text-xs text-negative">{errors.import_period}</p>
                    {/if}

                    {#if period === 'range'}
                        <div class="grid gap-1.5">
                            <span class="text-sm font-medium">Dates</span>
                            <DateRangePicker
                                from={editingPeriod?.import_from ?? null}
                                to={editingPeriod?.import_until ?? null}
                                fromName="import_from"
                                toName="import_until"
                            />
                            {#if errors.import_from || errors.import_until}
                                <p class="text-xs text-negative">{errors.import_from ?? errors.import_until}</p>
                            {:else}
                                <p class="text-xs text-muted-foreground">Both days are included.</p>
                            {/if}
                        </div>
                    {/if}

                    <Dialog.Footer>
                        <Button variant="ghost" onclick={() => (editingPeriod = null)}>Cancel</Button>
                        <Button type="submit" disabled={processing}>Save and import</Button>
                    </Dialog.Footer>
                {/snippet}
            </Form>
        {/if}
    </Dialog.Content>
</Dialog.Root>

<Dialog.Root open={editingBanks !== null} onOpenChange={(open) => !open && (editingBanks = null)}>
    <Dialog.Content>
        <Dialog.Header>
            <Dialog.Title>Banks</Dialog.Title>
            <Dialog.Description>
                Only emails from these addresses in {editingBanks?.email} are imported, each read by its bank. Adding one imports the chosen
                period from it now. Removing one keeps the emails already imported.
            </Dialog.Description>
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
                                Remove
                            </Button>
                        </li>
                    {/each}
                </ul>
            {:else}
                <p class="text-sm text-negative">No bank yet, so nothing is imported from this account.</p>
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
                        <Field id="bank" label="Bank" error={errors.bank}>
                            <NativeSelect.Root id="bank" name="bank" value={newBank} onchange={(event) => pickBank(event.currentTarget.value)} class="w-full">
                                {#each banks as bank (bank.key)}
                                    <NativeSelect.Option value={bank.key}>{bank.name}</NativeSelect.Option>
                                {/each}
                            </NativeSelect.Root>
                        </Field>
                        <Field id="sender" label="Sender address" error={errors.sender}>
                            <Input id="sender" name="sender" type="email" bind:value={newSender} required class="font-mono" />
                        </Field>
                    </div>
                    <Dialog.Footer>
                        <Button variant="ghost" onclick={() => (editingBanks = null)}>Done</Button>
                        <Button type="submit" disabled={processing}><Plus />Add and import</Button>
                    </Dialog.Footer>
                {/snippet}
            </Form>
        {/if}
    </Dialog.Content>
</Dialog.Root>

<Dialog.Root open={disconnecting !== null} onOpenChange={(open) => !open && (disconnecting = null)}>
    <Dialog.Content>
        <Dialog.Header>
            <Dialog.Title>Disconnect {disconnecting?.email}?</Dialog.Title>
            <Dialog.Description>OkaneDesu's access is revoked at Google and the emails it imported are removed.</Dialog.Description>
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
                            Also delete transactions imported from this account
                            <span class="text-xs text-muted-foreground">Transactions you added by hand are kept either way.</span>
                        </Label>
                    </div>
                    <Dialog.Footer>
                        <Button variant="ghost" onclick={() => (disconnecting = null)}>Cancel</Button>
                        <Button type="submit" variant="destructive" disabled={processing}>Disconnect</Button>
                    </Dialog.Footer>
                {/snippet}
            </Form>
        {/if}
    </Dialog.Content>
</Dialog.Root>
