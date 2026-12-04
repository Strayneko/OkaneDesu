<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import ArrowLeft from '@lucide/svelte/icons/arrow-left';
    import Inbox from '@lucide/svelte/icons/inbox';
    import EmptyState from '@/components/EmptyState.svelte';
    import Notice from '@/components/Notice.svelte';
    import PageHeader from '@/components/PageHeader.svelte';
    import Panel from '@/components/Panel.svelte';
    import Tag from '@/components/Tag.svelte';
    import * as Table from '@/components/ui/table';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { dateTime } from '@/lib/format';
    import type { EmailMessage, Integration, SyncRun } from '@/types';

    interface Props {
        integration: Integration;
        run: SyncRun;
        emails: EmailMessage[];
    }

    let { integration, run, emails }: Props = $props();

    const runTone = { running: 'stamp', succeeded: 'positive', failed: 'negative' } as const;
    const runLabel = { running: 'Running', succeeded: 'Done', failed: 'Failed' } as const;
    const kindLabel = { initial: 'Import', incremental: 'New emails', resync: 'Full resync' } as const;

    const emailStatus = {
        pending: { label: 'Pending', tone: 'neutral' },
        processed: { label: 'Recorded', tone: 'positive' },
        ignored: { label: 'Ignored', tone: 'neutral' },
        duplicate: { label: 'Duplicate', tone: 'neutral' },
        needs_review: { label: 'Needs review', tone: 'warning' },
        failed: { label: 'Failed', tone: 'negative' },
    } as const;
</script>

<AppLayout>
    <PageHeader title="Sync details" description="{kindLabel[run.kind]} on {integration.email}, started {dateTime(run.started_at)}.">
        {#snippet back()}
            <Link href="/integrations" class="inline-flex items-center gap-1.5 text-sm text-subtle transition-colors duration-150 hover:text-foreground">
                <ArrowLeft class="size-4" />Gmail sync
            </Link>
        {/snippet}
    </PageHeader>

    {#if run.error}
        <Notice tone="negative">{run.error}</Notice>
    {/if}

    <Panel title="Imported emails" description="The {emails.length} new emails this sync found, newest first" flush>
        {#snippet actions()}
            <Tag tone={runTone[run.status]} dot live={run.status === 'running'}>{runLabel[run.status]}</Tag>
        {/snippet}
        {#if emails.length}
            <div class="border-t">
                <Table.Root>
                    <Table.Header>
                        <Table.Row class="hover:bg-transparent">
                            <Table.Head class="h-9 pl-5 text-xs font-normal text-muted-foreground">Received</Table.Head>
                            <Table.Head class="h-9 text-xs font-normal text-muted-foreground">Subject</Table.Head>
                            <Table.Head class="h-9 text-xs font-normal text-muted-foreground">From</Table.Head>
                            <Table.Head class="h-9 pr-5 text-xs font-normal text-muted-foreground">Status</Table.Head>
                        </Table.Row>
                    </Table.Header>
                    <Table.Body>
                        {#each emails as email (email.id)}
                            <Table.Row>
                                <Table.Cell class="pl-5 whitespace-nowrap text-subtle">{dateTime(email.received_at)}</Table.Cell>
                                <Table.Cell class="max-w-md truncate" title={email.subject}>{email.subject}</Table.Cell>
                                <Table.Cell class="max-w-56 truncate font-mono text-xs text-subtle" title={email.sender}>{email.sender}</Table.Cell>
                                <Table.Cell class="pr-5">
                                    <Tag tone={emailStatus[email.status].tone} dot>{emailStatus[email.status].label}</Tag>
                                    {#if email.error}
                                        <span class="mt-1 block max-w-xs truncate text-xs text-negative" title={email.error}>{email.error}</span>
                                    {/if}
                                </Table.Cell>
                            </Table.Row>
                        {/each}
                    </Table.Body>
                </Table.Root>
            </div>
        {:else}
            <EmptyState icon={Inbox} title="No emails listed">
                This sync found no new emails, or it ran before syncs kept track of the emails they import.
            </EmptyState>
        {/if}
    </Panel>
</AppLayout>
