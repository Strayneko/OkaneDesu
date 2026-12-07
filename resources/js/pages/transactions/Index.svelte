<script lang="ts">
    import { t } from '@/lib/i18n';
    import { Form, Link, page } from '@inertiajs/svelte';
    import ArrowLeftRight from '@lucide/svelte/icons/arrow-left-right';
    import ChevronRight from '@lucide/svelte/icons/chevron-right';
    import Mail from '@lucide/svelte/icons/mail';
    import Plus from '@lucide/svelte/icons/plus';
    import Search from '@lucide/svelte/icons/search';
    import DateRangePicker from '@/components/DateRangePicker.svelte';
    import EmptyState from '@/components/EmptyState.svelte';
    import Money from '@/components/Money.svelte';
    import PageHeader from '@/components/PageHeader.svelte';
    import Pagination from '@/components/Pagination.svelte';
    import Tag from '@/components/Tag.svelte';
    import { buttonVariants } from '@/components/ui/button';
    import { Input } from '@/components/ui/input';
    import * as NativeSelect from '@/components/ui/native-select';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { dayKey, dayLabel, time } from '@/lib/format';
    import { EDGE, kindEdge } from '@/lib/transactions';
    import { cn } from '@/lib/utils';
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

    // Carried into the edit page so saving lands back on this page and filters.
    const listQuery = $derived(new URL(page.url, 'http://x').search);
    const accountName = $derived(new Map(accounts.map((account) => [account.id, account.name])));
    const accountCurrency = $derived(new Map(accounts.map((account) => [account.id, account.currency])));
    const categoryById = $derived(new Map(categories.map((category) => [category.id, category])));
    const filtering = $derived(Object.values(filters).some((value) => value !== null && value !== ''));
    let filterForm: Form | undefined = $state();
    let searchTimer: ReturnType<typeof setTimeout> | undefined;

    function applyFilters() {
        clearTimeout(searchTimer);
        filterForm?.submit();
    }

    function applySearchSoon() {
        clearTimeout(searchTimer);
        searchTimer = setTimeout(applyFilters, 400);
    }

    const direction = { income: 'in', expense: 'out', transfer: 'move' } as const;
    const statusTone = { confirmed: 'neutral', pending: 'warning', reversed: 'neutral', refunded: 'stamp' } as const;
    const types: TransactionType[] = ['expense', 'income', 'transfer'];
    const statuses: TransactionStatus[] = ['confirmed', 'pending', 'reversed', 'refunded'];

    const days = $derived(
        transactions.data.reduce<{ key: string; label: string; net: Map<string, number>; rows: Transaction[] }[]>(
            (groups, transaction) => {
                const key = dayKey(transaction.occurred_at);
                let group = groups.at(-1);
                if (group?.key !== key) {
                    group = { key, label: dayLabel(transaction.occurred_at), net: new Map(), rows: [] };
                    groups.push(group);
                }
                group.rows.push(transaction);
                if (transaction.kind !== 'transfer' && transaction.status !== 'reversed') {
                    const signed = Number(transaction.amount) * (transaction.kind === 'income' ? 1 : -1);
                    group.net.set(transaction.currency, (group.net.get(transaction.currency) ?? 0) + signed);
                }
                return groups;
            },
            [],
        ),
    );
</script>

<AppLayout>
    <PageHeader guide="transactions"
        title={t('transactions.title')}
        description={transactions.total
            ? t(filtering ? 'transactions.count_filtered' : 'transactions.count_all', {
                  count: transactions.total,
                  total: transactions.total.toLocaleString('id-ID'),
              })
            : undefined}
    >
        {#snippet actions()}
            <Link href="/transactions/create" class={buttonVariants()}><Plus />{t('common.new_transaction')}</Link>
        {/snippet}
    </PageHeader>

    <Form
        bind:this={filterForm}
        action="/transactions"
        method="get"
        options={{ preserveState: true, preserveScroll: true, replace: true }}
        onchange={(event: Event) => (event.target as HTMLElement).tagName === 'SELECT' && applyFilters()}
        class="flex flex-col gap-3 rounded-xl border bg-card p-3"
    >
        <div class="flex flex-col gap-3 lg:flex-row">
            <div class="relative flex-1">
                <Search class="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" />
                <Input
                    name="search"
                    type="search"
                    placeholder={t('transactions.search_placeholder')}
                    value={filters.search ?? ''}
                    class="pl-9"
                    aria-label={t('transactions.search')}
                    oninput={applySearchSoon}
                    onkeydown={(event: KeyboardEvent) => event.key === 'Enter' && clearTimeout(searchTimer)}
                />
            </div>
            <DateRangePicker from={filters.from} to={filters.to} class="lg:w-72" onchange={applyFilters} />
        </div>
        <div class="flex flex-wrap items-center gap-2">
            <NativeSelect.Root name="account" value={String(filters.account ?? '')} aria-label={t('common.account')}>
                <NativeSelect.Option value="">{t('transactions.all_accounts')}</NativeSelect.Option>
                {#each accounts as account (account.id)}
                    <NativeSelect.Option value={String(account.id)}>{account.name}</NativeSelect.Option>
                {/each}
            </NativeSelect.Root>
            <NativeSelect.Root name="category" value={String(filters.category ?? '')} aria-label={t('common.category')}>
                <NativeSelect.Option value="">{t('transactions.all_categories')}</NativeSelect.Option>
                <NativeSelect.Option value="0">{t('common.uncategorized')}</NativeSelect.Option>
                {#each categories as category (category.id)}
                    <NativeSelect.Option value={String(category.id)}>{category.name}</NativeSelect.Option>
                {/each}
            </NativeSelect.Root>
            <NativeSelect.Root name="kind" value={filters.kind ?? ''} aria-label={t('transactions.type')}>
                <NativeSelect.Option value="">{t('transactions.all_types')}</NativeSelect.Option>
                {#each types as type (type)}
                    <NativeSelect.Option value={type}>{t(`enums.transaction_type.${type}`)}</NativeSelect.Option>
                {/each}
            </NativeSelect.Root>
            <NativeSelect.Root name="status" value={filters.status ?? ''} aria-label={t('common.status')}>
                <NativeSelect.Option value="">{t('transactions.all_statuses')}</NativeSelect.Option>
                {#each statuses as status (status)}
                    <NativeSelect.Option value={status}>{t(`enums.transaction_status.${status}`)}</NativeSelect.Option>
                {/each}
            </NativeSelect.Root>
            {#if filtering}
                <Link href="/transactions" class={cn(buttonVariants({ variant: 'ghost' }), 'ml-auto')}>{t('common.clear_filters')}</Link>
            {/if}
        </div>
    </Form>

    {#if days.length}
        <div class="flex flex-col gap-6">
            {#each days as day (day.key)}
                <section class="overflow-hidden rounded-xl border bg-card" aria-label={day.label}>
                    <header class="flex h-10 items-center justify-between gap-4 border-b bg-muted/50 px-4 md:px-5">
                        <h2 class="text-sm font-medium">{day.label}</h2>
                        <div class="flex gap-3">
                            {#each [...day.net] as [currency, net] (currency)}
                                <Money
                                    amount={Math.abs(net)}
                                    {currency}
                                    direction={net >= 0 ? 'in' : 'out'}
                                    class="text-xs text-muted-foreground"
                                />
                            {/each}
                        </div>
                    </header>
                    <ul>
                        {#each day.rows as transaction (transaction.id)}
                            {@const category = transaction.category_id ? categoryById.get(transaction.category_id) : undefined}
                            <li class="border-b last:border-b-0">
                                <Link
                                    href={`/transactions/${transaction.id}/edit${listQuery}`}
                                    class={[
                                        'group grid min-h-14 grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 px-4 py-2.5 transition-colors duration-150 outline-none hover:bg-muted/60 focus-visible:bg-muted/60 md:grid-cols-[3rem_minmax(0,1fr)_11rem_6rem_10rem] md:gap-x-4 md:px-5',
                                        EDGE,
                                        kindEdge[transaction.kind],
                                        transaction.status === 'reversed' && 'before:opacity-30',
                                    ]}
                                >
                                    <span class="hidden font-mono text-xs text-muted-foreground tabular-nums md:block">{time(transaction.occurred_at)}</span>
                                    <div class="flex min-w-0 flex-col">
                                        <span class="flex items-center gap-2">
                                            <span class={['truncate text-sm font-medium', transaction.status === 'reversed' && 'text-muted-foreground line-through']}>
                                                {transaction.description}
                                            </span>
                                            {#if transaction.source === 'email'}
                                                <Mail class="size-3.5 shrink-0 text-muted-foreground" aria-label={t('transactions.from_email')} />
                                            {/if}
                                        </span>
                                        <span class="truncate text-xs text-muted-foreground">
                                            <span class="font-mono md:hidden">{time(transaction.occurred_at)} · </span>{[
                                                transaction.counterparty,
                                                [transaction.financial_account_id, transaction.transfer_account_id]
                                                    .filter((id) => id !== null)
                                                    .map((id) => accountName.get(id))
                                                    .join(' → '),
                                            ]
                                                .filter(Boolean)
                                                .join(' · ')}
                                        </span>
                                    </div>
                                    <span class="hidden min-w-0 items-center gap-2 text-sm md:flex">
                                        {#if category}
                                            <span class="size-2 shrink-0 rounded-full" style:background-color={category.color ?? 'var(--chart-4)'}></span>
                                            <span class="truncate">{category.name}</span>
                                            {#if transaction.category_source === 'rule'}
                                                <span class="shrink-0 text-xs text-muted-foreground">{t('transactions.by_rule')}</span>
                                            {/if}
                                        {:else}
                                            <span class="text-muted-foreground">{t('common.uncategorized')}</span>
                                        {/if}
                                    </span>
                                    <span class="hidden justify-end md:flex">
                                        {#if transaction.status !== 'confirmed'}
                                            <Tag tone={statusTone[transaction.status]}>{t(`enums.transaction_status.${transaction.status}`)}</Tag>
                                        {/if}
                                    </span>
                                    <span class="flex items-center justify-end gap-2">
                                        <span class="flex flex-col items-end">
                                            <Money
                                                amount={transaction.amount}
                                                currency={transaction.currency}
                                                direction={direction[transaction.kind]}
                                                class="text-sm"
                                            />
                                            {#if transaction.transfer_amount && transaction.transfer_account_id}
                                                <Money
                                                    amount={transaction.transfer_amount}
                                                    currency={accountCurrency.get(transaction.transfer_account_id)}
                                                    class="text-xs text-muted-foreground"
                                                />
                                            {/if}
                                        </span>
                                        <ChevronRight class="size-4 text-muted-foreground/60 transition-colors duration-150 group-hover:text-foreground" />
                                    </span>
                                </Link>
                            </li>
                        {/each}
                    </ul>
                </section>
            {/each}
        </div>
    {:else}
        <div class="rounded-xl border bg-card">
            <EmptyState icon={ArrowLeftRight} title={filtering ? t('transactions.empty_filtered_title') : t('transactions.empty_title')}>
                {filtering ? t('transactions.empty_filtered_body') : t('transactions.empty_body')}
                {#snippet action()}
                    {#if filtering}
                        <Link href="/transactions" class={buttonVariants({ variant: 'outline', size: 'sm' })}>{t('common.clear_filters')}</Link>
                    {:else}
                        <Link href="/transactions/create" class={buttonVariants({ variant: 'outline', size: 'sm' })}>{t('common.new_transaction')}</Link>
                    {/if}
                {/snippet}
            </EmptyState>
        </div>
    {/if}

    <Pagination paginator={transactions} noun={t('transactions.noun')} />
</AppLayout>
