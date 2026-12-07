<script lang="ts">
    import { t } from '@/lib/i18n';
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

    const emailTone = {
        pending: 'neutral',
        processed: 'positive',
        ignored: 'neutral',
        duplicate: 'neutral',
        needs_review: 'warning',
        failed: 'negative',
    } as const;
</script>

<AppLayout>
    <PageHeader guide="sync_run"
        title={t('sync_run.title')}
        description={t('sync_run.description', { kind: t(`enums.run_kind.${run.kind}`), email: integration.email, date: dateTime(run.started_at) })}
    >
        {#snippet back()}
            <Link href="/integrations" class="inline-flex items-center gap-1.5 text-sm text-subtle transition-colors duration-150 hover:text-foreground">
                <ArrowLeft class="size-4" />{t('sync_run.back')}
            </Link>
        {/snippet}
    </PageHeader>

    {#if run.error}
        <Notice tone="negative">{run.error}</Notice>
    {/if}

    <Panel title={t('sync_run.emails_title')} description={t('sync_run.emails_description', { count: emails.length })} flush data-tour="sync_run.emails">
        {#snippet actions()}
            <Tag tone={runTone[run.status]} dot live={run.status === 'running'}>{t(`enums.run_status.${run.status}`)}</Tag>
        {/snippet}
        {#if emails.length}
            <div class="border-t">
                <Table.Root>
                    <Table.Header>
                        <Table.Row class="hover:bg-transparent">
                            <Table.Head class="h-9 pl-5 text-xs font-normal text-muted-foreground">{t('sync_run.received')}</Table.Head>
                            <Table.Head class="h-9 text-xs font-normal text-muted-foreground">{t('sync_run.subject')}</Table.Head>
                            <Table.Head class="h-9 text-xs font-normal text-muted-foreground">{t('sync_run.from')}</Table.Head>
                            <Table.Head class="h-9 pr-5 text-xs font-normal text-muted-foreground">{t('common.status')}</Table.Head>
                        </Table.Row>
                    </Table.Header>
                    <Table.Body>
                        {#each emails as email (email.id)}
                            <Table.Row>
                                <Table.Cell class="pl-5 whitespace-nowrap text-subtle">{dateTime(email.received_at)}</Table.Cell>
                                <Table.Cell class="max-w-md truncate" title={email.subject}>{email.subject}</Table.Cell>
                                <Table.Cell class="max-w-56 truncate font-mono text-xs text-subtle" title={email.sender}>{email.sender}</Table.Cell>
                                <Table.Cell class="pr-5">
                                    <Tag tone={emailTone[email.status]} dot>{t(`enums.email_status.${email.status}`)}</Tag>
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
            <EmptyState icon={Inbox} title={t('sync_run.empty_title')}>
                {t('sync_run.empty_body')}
            </EmptyState>
        {/if}
    </Panel>
</AppLayout>
