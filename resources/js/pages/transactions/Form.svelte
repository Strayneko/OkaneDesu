<script lang="ts">
    import { messages, t } from '@/lib/i18n';
    import { Form, Link, page, router } from '@inertiajs/svelte';
    import ArrowLeft from '@lucide/svelte/icons/arrow-left';
    import ConfirmDialog from '@/components/ConfirmDialog.svelte';
    import PageHeader from '@/components/PageHeader.svelte';
    import Panel from '@/components/Panel.svelte';
    import Tag from '@/components/Tag.svelte';
    import TransactionFields from '@/components/TransactionFields.svelte';
    import { Button, buttonVariants } from '@/components/ui/button';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { dateTime } from '@/lib/format';
    import type { Account, Audit, Category, Transaction } from '@/types';

    interface Props {
        transaction: Transaction | null;
        audits: Audit[];
        accounts: Account[];
        categories: Category[];
    }

    let { transaction, audits, accounts, categories }: Props = $props();

    let confirming = $state(false);
    const listQuery = $derived(new URL(page.url, 'http://x').search);

    const columns = messages.transaction_form.columns;
    const columnLabel = (column: string) => (column in columns ? t(`transaction_form.columns.${column as keyof typeof columns}`) : column);
    const auditTone = { created: 'positive', updated: 'neutral', deleted: 'negative' } as const;
</script>

<AppLayout>
    <PageHeader guide="transaction_form"
        title={transaction ? t('transaction_form.edit_title') : t('transaction_form.new_title')}
        description={transaction
            ? transaction.source === 'email'
                ? t('transaction_form.from_email')
                : t('transaction_form.by_hand')
            : t('transaction_form.new_description')}
    >
        {#snippet back()}
            <Link href={`/transactions${listQuery}`} class="inline-flex items-center gap-1.5 text-sm text-subtle transition-colors duration-150 hover:text-foreground">
                <ArrowLeft class="size-4" />{t('transaction_form.back')}
            </Link>
        {/snippet}
    </PageHeader>

    <div class="grid items-start gap-6 lg:grid-cols-3">
        <Form
            action={transaction ? `/transactions/${transaction.id}${listQuery}` : '/transactions'}
            method={transaction ? 'put' : 'post'}
            class="flex flex-col gap-8 rounded-xl border bg-card p-5 sm:p-6 lg:col-span-2"
        >
            {#snippet children({ errors, processing })}
                <TransactionFields {errors} {accounts} {categories} values={transaction ?? {}} />

                <div class="flex items-center gap-2 border-t pt-6">
                    <Button type="submit" disabled={processing}>{transaction ? t('common.save_changes') : t('common.add_transaction')}</Button>
                    <Link href={`/transactions${listQuery}`} class={buttonVariants({ variant: 'ghost' })}>{t('common.cancel')}</Link>
                    {#if transaction}
                        <Button type="button" variant="ghost" class="ml-auto text-negative hover:bg-negative/10 hover:text-negative" onclick={() => (confirming = true)}>
                            {t('common.delete')}
                        </Button>
                    {/if}
                </div>
            {/snippet}
        </Form>

        {#if audits.length}
            <Panel title={t('transaction_form.history')} data-tour="transaction_form.history">
                <ol class="flex flex-col gap-4 border-l pl-4">
                    {#each audits as audit (audit.id)}
                        <li class="relative flex flex-col gap-1.5">
                            <span class="absolute top-1.5 -left-[21px] size-2 rounded-full border-2 border-card bg-muted-foreground"></span>
                            <div class="flex items-center gap-2">
                                <Tag tone={auditTone[audit.action]}>{t(`enums.audit_action.${audit.action}`)}</Tag>
                                <span class="text-xs text-muted-foreground">{dateTime(audit.created_at)}</span>
                            </div>
                            {#if audit.action === 'updated'}
                                <dl class="flex flex-col gap-1 text-xs">
                                    {#each Object.entries(audit.changes as Record<string, { from: unknown; to: unknown }>) as [column, change] (column)}
                                        <div class="flex flex-wrap gap-x-1.5">
                                            <dt class="text-subtle">{columnLabel(column)}</dt>
                                            <dd class="font-mono break-all text-muted-foreground">
                                                <span class="line-through">{String(change.from ?? '—')}</span>
                                                → <span class="text-foreground">{String(change.to ?? '—')}</span>
                                            </dd>
                                        </div>
                                    {/each}
                                </dl>
                            {/if}
                        </li>
                    {/each}
                </ol>
            </Panel>
        {/if}
    </div>
</AppLayout>

<ConfirmDialog
    open={confirming}
    title={t('transaction_form.delete_title')}
    description={t('transaction_form.delete_body')}
    confirmLabel={t('transaction_form.delete_confirm')}
    onConfirm={() => transaction && router.delete(`/transactions/${transaction.id}${listQuery}`)}
    onCancel={() => (confirming = false)}
/>
