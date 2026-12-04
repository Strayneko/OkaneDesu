<script lang="ts">
    import { Form, Link, router } from '@inertiajs/svelte';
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

    const columnLabels: Record<string, string> = {
        financial_account_id: 'Account',
        category_id: 'Category',
        category_source: 'Category set by',
        kind: 'Type',
        amount: 'Amount',
        fee: 'Fee',
        description: 'Description',
        counterparty: 'Counterparty',
        occurred_at: 'Date',
        status: 'Status',
    };
    const auditTone = { created: 'positive', updated: 'neutral', deleted: 'negative' } as const;
</script>

<AppLayout>
    <PageHeader
        title={transaction ? 'Edit transaction' : 'New transaction'}
        description={transaction
            ? transaction.source === 'email'
                ? 'Imported from a bank email. Every change you make here is kept in its history.'
                : 'Entered by hand. Every change you make here is kept in its history.'
            : 'Record cash spending or anything the bank emails missed.'}
    >
        {#snippet back()}
            <Link href="/transactions" class="inline-flex items-center gap-1.5 text-sm text-subtle transition-colors duration-150 hover:text-foreground">
                <ArrowLeft class="size-4" />Transactions
            </Link>
        {/snippet}
    </PageHeader>

    <div class="grid items-start gap-6 lg:grid-cols-3">
        <Form
            action={transaction ? `/transactions/${transaction.id}` : '/transactions'}
            method={transaction ? 'put' : 'post'}
            class="flex flex-col gap-8 rounded-xl border bg-card p-5 sm:p-6 lg:col-span-2"
        >
            {#snippet children({ errors, processing })}
                <TransactionFields {errors} {accounts} {categories} values={transaction ?? {}} />

                <div class="flex items-center gap-2 border-t pt-6">
                    <Button type="submit" disabled={processing}>{transaction ? 'Save changes' : 'Add transaction'}</Button>
                    <Link href="/transactions" class={buttonVariants({ variant: 'ghost' })}>Cancel</Link>
                    {#if transaction}
                        <Button type="button" variant="ghost" class="ml-auto text-negative hover:bg-negative/10 hover:text-negative" onclick={() => (confirming = true)}>
                            Delete
                        </Button>
                    {/if}
                </div>
            {/snippet}
        </Form>

        {#if audits.length}
            <Panel title="History">
                <ol class="flex flex-col gap-4 border-l pl-4">
                    {#each audits as audit (audit.id)}
                        <li class="relative flex flex-col gap-1.5">
                            <span class="absolute top-1.5 -left-[21px] size-2 rounded-full border-2 border-card bg-muted-foreground"></span>
                            <div class="flex items-center gap-2">
                                <Tag tone={auditTone[audit.action]} class="capitalize">{audit.action}</Tag>
                                <span class="text-xs text-muted-foreground">{dateTime(audit.created_at)}</span>
                            </div>
                            {#if audit.action === 'updated'}
                                <dl class="flex flex-col gap-1 text-xs">
                                    {#each Object.entries(audit.changes as Record<string, { from: unknown; to: unknown }>) as [column, change] (column)}
                                        <div class="flex flex-wrap gap-x-1.5">
                                            <dt class="text-subtle">{columnLabels[column] ?? column}</dt>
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
    title="Delete this transaction?"
    description="It's removed from your balances and spending totals."
    confirmLabel="Delete transaction"
    onConfirm={() => transaction && router.delete(`/transactions/${transaction.id}`)}
    onCancel={() => (confirming = false)}
/>
