<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';
    import { Badge } from '@/components/ui/badge';
    import { Button, buttonVariants } from '@/components/ui/button';
    import { Input } from '@/components/ui/input';
    import * as NativeSelect from '@/components/ui/native-select';
    import * as Table from '@/components/ui/table';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { dateTime, money } from '@/lib/format';
    import type { Account, Category, Paginator, Transaction, TransactionStatus, TransactionType } from '@/types';

    interface Filters {
        from: string | null;
        to: string | null;
        account: number | null;
        category: number | null;
        kind: TransactionType | null;
        status: TransactionStatus | null;
        search: string | null;
    }

    interface Props {
        transactions: Paginator<Transaction>;
        filters: Filters;
        accounts: Account[];
        categories: Category[];
    }

    let { transactions, filters, accounts, categories }: Props = $props();

    const accountName = $derived(new Map(accounts.map((account) => [account.id, account.name])));
    const categoryName = $derived(new Map(categories.map((category) => [category.id, category.name])));
    const amountClass: Record<TransactionType, string> = {
        income: 'text-green-600 dark:text-green-400',
        expense: '',
        transfer: 'text-muted-foreground',
    };
</script>

<AppLayout title="Transactions">
    <div class="flex flex-wrap items-end justify-between gap-2">
        <Form action="/transactions" method="get" class="flex flex-wrap items-end gap-2">
            <Input name="search" placeholder="Search" value={filters.search ?? ''} class="w-48" />
            <Input name="from" type="date" value={filters.from ?? ''} class="w-40" aria-label="From" />
            <Input name="to" type="date" value={filters.to ?? ''} class="w-40" aria-label="To" />
            <NativeSelect.Root name="account" value={String(filters.account ?? '')} aria-label="Account">
                <NativeSelect.Option value="">All accounts</NativeSelect.Option>
                {#each accounts as account (account.id)}
                    <NativeSelect.Option value={String(account.id)}>{account.name}</NativeSelect.Option>
                {/each}
            </NativeSelect.Root>
            <NativeSelect.Root name="category" value={String(filters.category ?? '')} aria-label="Category">
                <NativeSelect.Option value="">All categories</NativeSelect.Option>
                {#each categories as category (category.id)}
                    <NativeSelect.Option value={String(category.id)}>{category.name}</NativeSelect.Option>
                {/each}
            </NativeSelect.Root>
            <NativeSelect.Root name="kind" value={filters.kind ?? ''} aria-label="Type">
                <NativeSelect.Option value="">All types</NativeSelect.Option>
                <NativeSelect.Option value="expense">Expense</NativeSelect.Option>
                <NativeSelect.Option value="income">Income</NativeSelect.Option>
                <NativeSelect.Option value="transfer">Transfer</NativeSelect.Option>
            </NativeSelect.Root>
            <NativeSelect.Root name="status" value={filters.status ?? ''} aria-label="Status">
                <NativeSelect.Option value="">All statuses</NativeSelect.Option>
                <NativeSelect.Option value="confirmed">Confirmed</NativeSelect.Option>
                <NativeSelect.Option value="pending">Pending</NativeSelect.Option>
                <NativeSelect.Option value="reversed">Reversed</NativeSelect.Option>
                <NativeSelect.Option value="refunded">Refunded</NativeSelect.Option>
            </NativeSelect.Root>
            <Button type="submit" variant="secondary">Filter</Button>
            <Link href="/transactions" class={buttonVariants({ variant: 'ghost' })}>Reset</Link>
        </Form>
        <Link href="/transactions/create" class={buttonVariants()}>New transaction</Link>
    </div>

    <Table.Root>
        <Table.Header>
            <Table.Row>
                <Table.Head>Date</Table.Head>
                <Table.Head>Description</Table.Head>
                <Table.Head>Account</Table.Head>
                <Table.Head>Category</Table.Head>
                <Table.Head class="text-right">Amount</Table.Head>
                <Table.Head></Table.Head>
            </Table.Row>
        </Table.Header>
        <Table.Body>
            {#each transactions.data as transaction (transaction.id)}
                <Table.Row>
                    <Table.Cell class="whitespace-nowrap">{dateTime(transaction.occurred_at)}</Table.Cell>
                    <Table.Cell>
                        <div class="font-medium">{transaction.description}</div>
                        {#if transaction.counterparty}
                            <div class="text-xs text-muted-foreground">{transaction.counterparty}</div>
                        {/if}
                    </Table.Cell>
                    <Table.Cell>{accountName.get(transaction.financial_account_id)}</Table.Cell>
                    <Table.Cell>
                        {transaction.category_id ? categoryName.get(transaction.category_id) : '—'}
                        {#if transaction.category_source === 'rule'}<Badge variant="outline">rule</Badge>{/if}
                    </Table.Cell>
                    <Table.Cell class="text-right whitespace-nowrap {amountClass[transaction.kind]}">
                        {transaction.kind === 'expense' ? '−' : ''}{money(transaction.amount, transaction.currency)}
                        {#if transaction.status !== 'confirmed'}<Badge variant="secondary">{transaction.status}</Badge>{/if}
                    </Table.Cell>
                    <Table.Cell class="text-right">
                        <Link href={`/transactions/${transaction.id}/edit`} class={buttonVariants({ variant: 'ghost', size: 'sm' })}>
                            Edit
                        </Link>
                    </Table.Cell>
                </Table.Row>
            {:else}
                <Table.Row>
                    <Table.Cell colspan={6} class="text-center text-muted-foreground">No transactions found.</Table.Cell>
                </Table.Row>
            {/each}
        </Table.Body>
    </Table.Root>

    {#if transactions.last_page > 1}
        <div class="flex items-center justify-between text-sm text-muted-foreground">
            <span>{transactions.from}–{transactions.to} of {transactions.total}</span>
            <div class="flex gap-2">
                {#if transactions.prev_page_url}
                    <Link href={transactions.prev_page_url} class={buttonVariants({ variant: 'outline', size: 'sm' })}>Previous</Link>
                {/if}
                {#if transactions.next_page_url}
                    <Link href={transactions.next_page_url} class={buttonVariants({ variant: 'outline', size: 'sm' })}>Next</Link>
                {/if}
            </div>
        </div>
    {/if}
</AppLayout>
