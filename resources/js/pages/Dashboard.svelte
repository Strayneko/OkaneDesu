<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import { Badge } from '@/components/ui/badge';
    import { buttonVariants } from '@/components/ui/button';
    import * as Card from '@/components/ui/card';
    import * as Table from '@/components/ui/table';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { dateTime, money } from '@/lib/format';
    import type { Category, Integration, Transaction } from '@/types';

    interface Balance {
        id: number;
        name: string;
        currency: string;
        calculated: string;
        confirmed: string | null;
        confirmed_at: string | null;
    }

    interface MonthTotals {
        currency: string;
        income: string;
        expense: string;
    }

    interface CategorySpend {
        category_id: number | null;
        currency: string;
        total: string;
    }

    interface Props {
        month_start: string;
        balances: Balance[];
        month: MonthTotals[];
        spending: CategorySpend[];
        recent: Transaction[];
        categories: Category[];
        integrations: Integration[];
        review_count: number;
    }

    let { month_start, balances, month, spending, recent, categories, integrations, review_count }: Props = $props();

    const monthName = $derived(
        new Intl.DateTimeFormat('id-ID', { month: 'long', year: 'numeric' }).format(new Date(`${month_start}T00:00:00`)),
    );
    const categoryById = $derived(new Map(categories.map((category) => [category.id, category])));
    const largestSpend = $derived(Math.max(1, ...spending.map((row) => Number(row.total))));
    const statusVariant = { active: 'default', revoked: 'destructive', error: 'destructive' } as const;
</script>

<AppLayout title="Dashboard">
    <div class="grid gap-4 md:grid-cols-3">
        {#each month.length ? month : [{ currency: 'IDR', income: '0', expense: '0' }] as totals (totals.currency)}
            <Card.Root>
                <Card.Header>
                    <Card.Description>Income · {monthName}</Card.Description>
                    <Card.Title class="text-2xl text-green-600 dark:text-green-400">
                        {money(totals.income, totals.currency)}
                    </Card.Title>
                </Card.Header>
            </Card.Root>
            <Card.Root>
                <Card.Header>
                    <Card.Description>Expense · {monthName}</Card.Description>
                    <Card.Title class="text-2xl">{money(totals.expense, totals.currency)}</Card.Title>
                </Card.Header>
            </Card.Root>
            <Card.Root>
                <Card.Header>
                    <Card.Description>Net · {monthName}</Card.Description>
                    <Card.Title class="text-2xl">
                        {money(Number(totals.income) - Number(totals.expense), totals.currency)}
                    </Card.Title>
                </Card.Header>
            </Card.Root>
        {/each}
    </div>

    <div class="grid gap-4 lg:grid-cols-2">
        <Card.Root>
            <Card.Header>
                <Card.Title>Accounts</Card.Title>
                <Card.Description>Calculated from transactions, next to the last balance you confirmed.</Card.Description>
            </Card.Header>
            <Card.Content>
                <Table.Root>
                    <Table.Header>
                        <Table.Row>
                            <Table.Head>Account</Table.Head>
                            <Table.Head class="text-right">Calculated</Table.Head>
                            <Table.Head class="text-right">Confirmed</Table.Head>
                        </Table.Row>
                    </Table.Header>
                    <Table.Body>
                        {#each balances as balance (balance.id)}
                            <Table.Row>
                                <Table.Cell>{balance.name}</Table.Cell>
                                <Table.Cell class="text-right whitespace-nowrap">
                                    {money(balance.calculated, balance.currency)}
                                </Table.Cell>
                                <Table.Cell class="text-right whitespace-nowrap">
                                    {#if balance.confirmed !== null}
                                        <div>{money(balance.confirmed, balance.currency)}</div>
                                        {#if balance.confirmed_at}
                                            <div class="text-xs text-muted-foreground">{dateTime(balance.confirmed_at)}</div>
                                        {/if}
                                    {:else}
                                        <span class="text-muted-foreground">—</span>
                                    {/if}
                                </Table.Cell>
                            </Table.Row>
                        {:else}
                            <Table.Row>
                                <Table.Cell colspan={3} class="text-center text-muted-foreground">
                                    No accounts yet. <Link href="/financial-accounts/create" class="underline">Add one</Link>.
                                </Table.Cell>
                            </Table.Row>
                        {/each}
                    </Table.Body>
                </Table.Root>
            </Card.Content>
        </Card.Root>

        <Card.Root>
            <Card.Header>
                <Card.Title>Spending by category</Card.Title>
                <Card.Description>{monthName}</Card.Description>
            </Card.Header>
            <Card.Content class="space-y-3">
                {#each spending as row (`${row.category_id}-${row.currency}`)}
                    {@const category = row.category_id ? categoryById.get(row.category_id) : undefined}
                    <div class="space-y-1">
                        <div class="flex justify-between gap-2 text-sm">
                            <span>{category?.name ?? 'Uncategorized'}</span>
                            <span class="whitespace-nowrap">{money(row.total, row.currency)}</span>
                        </div>
                        <div class="h-2 rounded-full bg-muted">
                            <div
                                class="h-2 rounded-full bg-primary"
                                style:width="{(Number(row.total) / largestSpend) * 100}%"
                                style:background-color={category?.color ?? undefined}
                            ></div>
                        </div>
                    </div>
                {:else}
                    <p class="text-sm text-muted-foreground">No spending this month.</p>
                {/each}
            </Card.Content>
        </Card.Root>
    </div>

    <div class="grid gap-4 lg:grid-cols-3">
        <Card.Root class="lg:col-span-2">
            <Card.Header class="flex flex-row items-center justify-between">
                <Card.Title>Recent transactions</Card.Title>
                <Link href="/transactions" class={buttonVariants({ variant: 'ghost', size: 'sm' })}>View all</Link>
            </Card.Header>
            <Card.Content>
                <Table.Root>
                    <Table.Body>
                        {#each recent as transaction (transaction.id)}
                            <Table.Row>
                                <Table.Cell class="whitespace-nowrap text-muted-foreground">
                                    {dateTime(transaction.occurred_at)}
                                </Table.Cell>
                                <Table.Cell>
                                    <Link href={`/transactions/${transaction.id}/edit`} class="font-medium hover:underline">
                                        {transaction.description}
                                    </Link>
                                    {#if transaction.category_id}
                                        <div class="text-xs text-muted-foreground">
                                            {categoryById.get(transaction.category_id)?.name}
                                        </div>
                                    {/if}
                                </Table.Cell>
                                <Table.Cell
                                    class="text-right whitespace-nowrap {transaction.kind === 'income'
                                        ? 'text-green-600 dark:text-green-400'
                                        : ''}"
                                >
                                    {transaction.kind === 'expense' ? '−' : ''}{money(transaction.amount, transaction.currency)}
                                    {#if transaction.status !== 'confirmed'}<Badge variant="secondary">{transaction.status}</Badge>{/if}
                                </Table.Cell>
                            </Table.Row>
                        {:else}
                            <Table.Row>
                                <Table.Cell class="text-center text-muted-foreground">No transactions yet.</Table.Cell>
                            </Table.Row>
                        {/each}
                    </Table.Body>
                </Table.Root>
            </Card.Content>
        </Card.Root>

        <Card.Root>
            <Card.Header class="flex flex-row items-center justify-between">
                <Card.Title>Sync</Card.Title>
                <Link href="/integrations" class={buttonVariants({ variant: 'ghost', size: 'sm' })}>Settings</Link>
            </Card.Header>
            <Card.Content class="space-y-3 text-sm">
                {#each integrations as integration (integration.id)}
                    <div class="space-y-1">
                        <div class="flex items-center justify-between gap-2">
                            <span class="truncate">{integration.email}</span>
                            <Badge variant={statusVariant[integration.status]}>{integration.status}</Badge>
                        </div>
                        <div class="text-xs text-muted-foreground">
                            {integration.last_synced_at ? `Last synced ${dateTime(integration.last_synced_at)}` : 'Not synced yet'}
                        </div>
                        {#if integration.last_error}
                            <div class="text-xs text-destructive">{integration.last_error}</div>
                        {/if}
                    </div>
                {:else}
                    <p class="text-muted-foreground">
                        Gmail isn't connected. <Link href="/integrations" class="underline">Connect it</Link> to import MyBCA
                        emails.
                    </p>
                {/each}
                {#if review_count > 0}
                    <Link href="/email-messages" class="block rounded-md border px-3 py-2 hover:bg-muted">
                        {review_count} email{review_count === 1 ? '' : 's'} need review
                    </Link>
                {/if}
            </Card.Content>
        </Card.Root>
    </div>
</AppLayout>
