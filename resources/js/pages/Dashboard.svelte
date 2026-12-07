<script lang="ts">
    import { t } from '@/lib/i18n';
    import { Link, router } from '@inertiajs/svelte';
    import ArrowLeftRight from '@lucide/svelte/icons/arrow-left-right';
    import ChevronLeft from '@lucide/svelte/icons/chevron-left';
    import ChevronRight from '@lucide/svelte/icons/chevron-right';
    import Landmark from '@lucide/svelte/icons/landmark';
    import Plus from '@lucide/svelte/icons/plus';
    import RefreshCw from '@lucide/svelte/icons/refresh-cw';
    import EmptyState from '@/components/EmptyState.svelte';
    import Money from '@/components/Money.svelte';
    import Notice from '@/components/Notice.svelte';
    import PageHeader from '@/components/PageHeader.svelte';
    import Panel from '@/components/Panel.svelte';
    import Tag from '@/components/Tag.svelte';
    import DateRangePicker from '@/components/DateRangePicker.svelte';
    import { buttonVariants } from '@/components/ui/button';
    import SelectInput from '@/components/SelectInput.svelte';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { ago, DATE_LOCALE, dateTime, dayLabel, money, time } from '@/lib/format';
    import { cn } from '@/lib/utils';
    import { EDGE, kindEdge } from '@/lib/transactions';
    import type { Category, Integration, Transaction } from '@/types';

    interface Balance {
        id: number;
        name: string;
        currency: string;
        calculated: string;
        confirmed: string | null;
        confirmed_at: string | null;
    }

    interface PeriodTotals {
        currency: string;
        income: string;
        expense: string;
    }

    interface CategorySpend {
        category_id: number | null;
        currency: string;
        total: string;
    }

    interface DailyExpense {
        date: string;
        currency: string;
        total: string;
    }

    type PeriodKind = 'week' | 'month' | 'custom';

    interface Period {
        kind: PeriodKind;
        /** First and last day, inclusive, as WIB calendar dates */
        start: string;
        end: string;
    }

    interface Props {
        period: Period;
        /** First day of every period from the earliest transaction to now, newest first; empty for a custom range */
        periods: string[];
        today: string;
        daily: DailyExpense[];
        balances: Balance[];
        totals: PeriodTotals[];
        spending: CategorySpend[];
        recent: Transaction[];
        categories: Category[];
        integrations: Integration[];
        review_count: number;
    }

    let { period, periods, today, daily, balances, totals, spending, recent, categories, integrations, review_count }: Props = $props();

    const UNCATEGORIZED = 'var(--chart-4)';
    const DAY = 86_400_000;

    // Every date here is a WIB calendar day, so it is handled as a plain UTC date.
    const parse = (date: string) => new Date(`${date}T00:00:00Z`);
    const iso = (date: Date) => date.toISOString().slice(0, 10);
    const format = (date: Date, options: Intl.DateTimeFormatOptions) =>
        new Intl.DateTimeFormat(DATE_LOCALE, { ...options, timeZone: 'UTC' }).format(date);
    const shortDate = (date: Date) => format(date, { day: 'numeric', month: 'short' });

    const longDate = (date: Date) => format(date, { day: 'numeric', month: 'short', year: 'numeric' });

    function rangeLabel(first: Date, last: Date): string {
        if (first.getTime() === last.getTime()) return longDate(first);
        return `${first.getUTCFullYear() === last.getUTCFullYear() ? shortDate(first) : longDate(first)} – ${longDate(last)}`;
    }

    function periodLabel(kind: PeriodKind, start: string): string {
        const first = parse(start);
        if (kind === 'month') return format(first, { month: 'long', year: 'numeric' });
        return rangeLabel(first, new Date(first.getTime() + 6 * DAY));
    }

    // A custom range has no "this" or neighbours, so only weeks and months get a key for those labels.
    const stepKind = $derived(period.kind === 'custom' ? null : period.kind);
    const isCurrent = $derived(stepKind !== null && period.start === periods[0]);
    const label = $derived(stepKind ? periodLabel(stepKind, period.start) : rangeLabel(parse(period.start), parse(period.end)));
    const index = $derived(periods.indexOf(period.start));
    const older = $derived(periods[index + 1]);
    const newer = $derived(index > 0 ? periods[index - 1] : undefined);
    const named = $derived(stepKind && isCurrent ? t(`dashboard.period.${stepKind}.this_lower`) : label);
    const title = $derived(stepKind && isCurrent ? t(`dashboard.period.${stepKind}.this`) : label);

    const href = (kind: PeriodKind, date: string) => `/dashboard?period=${kind}&date=${date}`;
    const customHref = (from: string, to: string) => `/dashboard?period=custom&from=${from}&to=${to}`;
    const visit = (url: string) => router.visit(url, { preserveScroll: true });

    let rangeForm = $state<HTMLFormElement>();
    function applyRange() {
        const data = new FormData(rangeForm);
        const from = String(data.get('from') ?? '');
        const to = String(data.get('to') ?? '');
        visit(from && to ? customHref(from, to) : href('month', today));
    }

    const days = $derived(Math.round((parse(period.end).getTime() - parse(period.start).getTime()) / DAY) + 1);
    // A week, or a custom range of up to two weeks, gets a bar per day; anything longer a bar per week.
    const byDay = $derived(period.kind === 'week' || (period.kind === 'custom' && days <= 14));

    // Bars split the period into days, or into Monday-first weeks cut at the period's edges.
    // shortcut: a custom range of many months still gets a bar per week; bucket by month if long ranges get used.
    const buckets = $derived.by(() => {
        const start = parse(period.start);
        const end = parse(period.end);
        const todayDate = parse(today);
        const result: { key: string; label: string; range: string; from: Date; to: Date; partOf: string | null; week: string | null }[] = [];
        if (byDay) {
            for (let day = 0; day < days; day++) {
                const date = new Date(start.getTime() + day * DAY);
                result.push({ key: iso(date), label: format(date, { weekday: 'long' }), range: shortDate(date), from: date, to: date, partOf: null, week: null });
            }
        } else {
            let from = start;
            while (from <= end) {
                const monday = new Date(from.getTime() - ((from.getUTCDay() + 6) % 7) * DAY);
                const sunday = new Date(monday.getTime() + 6 * DAY);
                const to = sunday < end ? sunday : end;
                const range = from.getTime() === to.getTime() ? shortDate(from) : `${shortDate(from)} – ${shortDate(to)}`;
                // A week cut at the period's edge only counts the period's days; say which full week it belongs to.
                const partial = from > monday || to < sunday;
                result.push({
                    key: iso(from),
                    label: t('dashboard.week_number', { number: result.length + 1 }),
                    range,
                    from,
                    to,
                    partOf: partial ? `${shortDate(monday)} – ${shortDate(sunday)}` : null,
                    week: href('week', iso(monday)),
                });
                from = new Date(to.getTime() + DAY);
            }
        }
        return result.map((bucket) => ({
            ...bucket,
            current: bucket.from <= todayDate && todayDate <= bucket.to,
            future: bucket.from > todayDate,
        }));
    });

    // Days that count towards the average: the whole period, or up to today while it is running.
    const elapsedDays = $derived(isCurrent ? Math.round((parse(today).getTime() - parse(period.start).getTime()) / DAY) + 1 : days);

    const spendingBars = $derived.by(() => {
        const currencies = [...new Set(daily.map((row) => row.currency))];
        return (currencies.length ? currencies : ['IDR']).map((currency) => {
            const rows = daily.filter((row) => row.currency === currency);
            const sum = (from: Date, to: Date) =>
                rows.filter((row) => parse(row.date) >= from && parse(row.date) <= to).reduce((total, row) => total + Number(row.total), 0);
            const bars = buckets.map((bucket) => ({ ...bucket, total: sum(bucket.from, bucket.to) }));
            const max = Math.max(...bars.map((bar) => bar.total));
            const total = bars.reduce((all, bar) => all + bar.total, 0);
            return {
                currency,
                total,
                today: isCurrent ? sum(parse(today), parse(today)) : null,
                dailyAverage: total / elapsedDays,
                bars: bars.map((bar) => ({ ...bar, share: max ? bar.total / max : 0 })),
            };
        });
    });

    const categoryById = $derived(new Map(categories.map((category) => [category.id, category])));
    const totalRows = $derived(totals.length ? totals : [{ currency: 'IDR', income: '0', expense: '0' }]);

    const balanceTotals = $derived(
        Object.entries(
            balances.reduce<Record<string, number>>((sums, balance) => {
                sums[balance.currency] = (sums[balance.currency] ?? 0) + Number(balance.calculated);
                return sums;
            }, {}),
        ),
    );

    const spendingByCurrency = $derived(
        Object.entries(
            spending.reduce<Record<string, CategorySpend[]>>((groups, row) => {
                (groups[row.currency] ??= []).push(row);
                return groups;
            }, {}),
        ).map(([currency, rows]) => {
            const sorted = [...rows].sort((a, b) => Number(b.total) - Number(a.total));
            const total = sorted.reduce((sum, row) => sum + Number(row.total), 0);
            return {
                currency,
                total,
                rows: sorted.map((row) => {
                    const category = row.category_id ? categoryById.get(row.category_id) : undefined;
                    return {
                        key: `${row.category_id}-${row.currency}`,
                        // Only money out counts here, so the list matches the total; `0` means uncategorized.
                        href: `/transactions?category=${row.category_id ?? 0}&kind=expense&from=${period.start}&to=${period.end}`,
                        name: category?.name ?? t('common.uncategorized'),
                        color: category?.color ?? UNCATEGORIZED,
                        total: row.total,
                        share: total ? Number(row.total) / total : 0,
                    };
                }),
            };
        }),
    );

    const direction = { income: 'in', expense: 'out', transfer: 'move' } as const;
    const integrationTone = { active: 'positive', revoked: 'negative', error: 'negative' } as const;
</script>

<AppLayout>
    <PageHeader title={label} description={t('dashboard.description')}>
        {#snippet actions()}
            <Link href="/transactions/create" class={buttonVariants()}><Plus />{t('common.new_transaction')}</Link>
        {/snippet}
    </PageHeader>

    <nav class="flex flex-wrap items-center gap-2" aria-label={t('dashboard.period_nav')}>
        <div class="flex rounded-lg border p-0.5" role="group" aria-label={t('dashboard.show_by')}>
            {#each [{ kind: 'week', text: t('dashboard.week') }, { kind: 'month', text: t('dashboard.month') }, { kind: 'custom', text: t('dashboard.custom') }] as option (option.kind)}
                <Link
                    href={option.kind === 'custom'
                        ? customHref(period.start, period.end)
                        : href(option.kind as PeriodKind, period.kind === option.kind ? period.start : isCurrent ? today : period.start)}
                    preserveScroll
                    aria-current={period.kind === option.kind ? 'true' : undefined}
                    class={cn(
                        'flex h-7 items-center rounded-md px-3 text-sm transition-colors duration-150 outline-none focus-visible:ring-2 focus-visible:ring-ring',
                        period.kind === option.kind ? 'bg-muted font-medium text-foreground' : 'text-subtle hover:text-foreground',
                    )}
                >
                    {option.text}
                </Link>
            {/each}
        </div>
        {#if !stepKind}
            <form bind:this={rangeForm} class="contents" onsubmit={(event) => event.preventDefault()}>
                <DateRangePicker from={period.start} to={period.end} class="sm:w-72" onchange={applyRange} />
            </form>
        {:else}
        <div class="flex items-center gap-1">
            {#if older}
                <Link href={href(stepKind, older)} preserveScroll class={buttonVariants({ variant: 'ghost', size: 'icon' })} aria-label={t(`dashboard.period.${stepKind}.previous`)}>
                    <ChevronLeft />
                </Link>
            {:else}
                <span class={cn(buttonVariants({ variant: 'ghost', size: 'icon' }), 'pointer-events-none opacity-40')} aria-hidden="true"><ChevronLeft /></span>
            {/if}
            <SelectInput
                value={period.start}
                aria-label={t(`dashboard.period.${stepKind}.choose`)}
                items={periods.map((start, position) => ({
                    value: start,
                    label:
                        position === 0
                            ? t(`dashboard.period.${stepKind}.this`)
                            : position === 1
                              ? t(`dashboard.period.${stepKind}.last`)
                              : periodLabel(stepKind, start),
                }))}
                onchange={(start) => visit(href(stepKind, start))}
            />
            {#if newer}
                <Link href={href(stepKind, newer)} preserveScroll class={buttonVariants({ variant: 'ghost', size: 'icon' })} aria-label={t(`dashboard.period.${stepKind}.next`)}>
                    <ChevronRight />
                </Link>
            {:else}
                <span class={cn(buttonVariants({ variant: 'ghost', size: 'icon' }), 'pointer-events-none opacity-40')} aria-hidden="true"><ChevronRight /></span>
            {/if}
        </div>
        {#if !isCurrent}
            <Link href={href(stepKind, today)} preserveScroll class={buttonVariants({ variant: 'ghost', size: 'sm' })}>{t(`dashboard.period.${stepKind}.back`)}</Link>
        {/if}
        {/if}
    </nav>

    {#if review_count > 0}
        <Notice tone="warning">
            {t('dashboard.review_notice', { count: review_count })}
            {#snippet actions()}
                <Link href="/email-messages" class={buttonVariants({ variant: 'outline', size: 'sm' })}>{t('dashboard.review_emails')}</Link>
            {/snippet}
        </Notice>
    {/if}

    <div class="grid gap-6 lg:grid-cols-3">
        <Panel
            title={t('dashboard.spending.title')}
            description={t(`dashboard.spending.description.${byDay ? 'week' : period.kind}`, { period: named })}
            class="lg:col-span-2"
        >
            {#each spendingBars as group (group.currency)}
                <div class="flex flex-col gap-5">
                    <ul class="flex flex-col gap-4" aria-label={t('dashboard.spending.in_currency', { currency: group.currency })}>
                        {#each group.bars as bar (bar.key)}
                            <li class={cn('flex flex-col gap-1.5', bar.future && 'opacity-50')}>
                                <div class="flex items-baseline justify-between gap-3">
                                    <div class="flex min-w-0 flex-wrap items-baseline gap-x-2">
                                        {#if bar.week && !bar.future}
                                            <Link
                                                href={bar.week}
                                                preserveScroll
                                                class="rounded-sm text-sm font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring"
                                            >
                                                {bar.label}
                                            </Link>
                                        {:else}
                                            <span class="text-sm font-medium">{bar.label}</span>
                                        {/if}
                                        <span class="truncate text-xs text-muted-foreground">
                                            {bar.range}{bar.partOf ? ` · ${t('dashboard.part_of', { range: bar.partOf })}` : ''}
                                        </span>
                                        {#if bar.current}
                                            <Tag tone="stamp">{t(`dashboard.spending.current.${byDay ? 'week' : 'month'}`)}</Tag>
                                        {/if}
                                    </div>
                                    <Money amount={bar.total} currency={group.currency} class="text-sm font-medium" />
                                </div>
                                <div class="h-2.5 w-full overflow-hidden rounded-md bg-muted" aria-hidden="true">
                                    <div
                                        class="h-full rounded-md transition-[width] duration-200 ease-out-quint motion-reduce:transition-none"
                                        style:width="{bar.share * 100}%"
                                        style:min-width={bar.total > 0 ? '4px' : '0'}
                                        style:background-color={bar.current ? 'var(--chart-1)' : 'var(--chart-2)'}
                                    ></div>
                                </div>
                            </li>
                        {/each}
                    </ul>
                    <dl class="grid grid-cols-2 gap-4 border-t pt-4 sm:grid-cols-3">
                        <div class="flex flex-col gap-1">
                            <dt class="text-xs text-muted-foreground">{t('common.total')}</dt>
                            <dd><Money amount={group.total} currency={group.currency} class="text-lg font-medium" /></dd>
                        </div>
                        <div class="flex flex-col gap-1">
                            <dt class="text-xs text-muted-foreground">{t('dashboard.spending.daily_average', { count: elapsedDays })}</dt>
                            <dd><Money amount={group.dailyAverage} currency={group.currency} class="text-lg font-medium" /></dd>
                        </div>
                        {#if group.today !== null}
                            <div class="flex flex-col gap-1">
                                <dt class="text-xs text-muted-foreground">{t('common.today')}</dt>
                                <dd><Money amount={group.today} currency={group.currency} class="text-lg font-medium" /></dd>
                            </div>
                        {/if}
                    </dl>
                </div>
            {/each}
        </Panel>

        <Panel {title} description={t('dashboard.totals.description', { period: named })}>
            {#each totalRows as row (row.currency)}
                {@const net = Number(row.income) - Number(row.expense)}
                <dl class="flex flex-col">
                    <div class="flex h-11 items-center justify-between gap-3 border-b">
                        <dt class="text-sm text-subtle">{t('dashboard.totals.money_in')}</dt>
                        <dd><Money amount={row.income} currency={row.currency} direction={Number(row.income) > 0 ? 'in' : undefined} class="text-sm" /></dd>
                    </div>
                    <div class="flex h-11 items-center justify-between gap-3 border-b">
                        <dt class="text-sm text-subtle">{t('dashboard.totals.money_out')}</dt>
                        <dd><Money amount={row.expense} currency={row.currency} direction={Number(row.expense) > 0 ? 'out' : undefined} class="text-sm" /></dd>
                    </div>
                    <div class="flex flex-col gap-2 pt-4">
                        <dt class="text-sm text-subtle">{t('dashboard.totals.net')}</dt>
                        <dd class="w-fit ledger-total">
                            <Money
                                amount={Math.abs(net)}
                                currency={row.currency}
                                direction={net >= 0 ? 'in' : 'out'}
                                class="text-2xl font-medium {net >= 0 ? 'text-stamp' : 'text-negative'}"
                            />
                        </dd>
                    </div>
                </dl>
            {/each}
        </Panel>
    </div>

    <div class="grid gap-6 lg:grid-cols-3">
        <Panel title={t('dashboard.where.title')} description={t('dashboard.where.description', { period: named })} class="lg:col-span-2">
            {#each spendingByCurrency as group (group.currency)}
                <div class="flex flex-col gap-5">
                    <div class="flex h-3 w-full gap-0.5 overflow-hidden rounded-md" role="img" aria-label={t('dashboard.where.share')}>
                        {#each group.rows as row (row.key)}
                            <div
                                class="h-full first:rounded-l-md last:rounded-r-md"
                                style:flex-grow={row.share}
                                style:flex-basis="0"
                                style:background-color={row.color}
                                title="{row.name}: {money(row.total, group.currency)}"
                            ></div>
                        {/each}
                    </div>
                    <ol class={['grid gap-x-8', group.rows.length > 4 && 'xl:grid-cols-2']}>
                        {#each group.rows as row (row.key)}
                            <li class="border-b border-border/60">
                                <Link href={row.href} class="-mx-2 flex h-9 items-center gap-3 rounded-md px-2 text-sm transition-colors hover:bg-muted">
                                    <span class="size-2 shrink-0 rounded-full" style:background-color={row.color}></span>
                                    <span class="min-w-0 flex-1 truncate">{row.name}</span>
                                    <span class="w-10 text-right font-mono text-xs text-muted-foreground tabular-nums">
                                        {Math.round(row.share * 100)}%
                                    </span>
                                    <Money amount={row.total} currency={group.currency} class="text-right" />
                                </Link>
                            </li>
                        {/each}
                    </ol>
                </div>
            {:else}
                <EmptyState icon={ArrowLeftRight} title={t('dashboard.where.empty_title', { period: named })}>
                    {t('dashboard.where.empty_body')}
                </EmptyState>
            {/each}
        </Panel>

        <Panel title={t('dashboard.balances.title')} description={t('dashboard.balances.description')} flush>
            {#snippet actions()}
                <Link href="/financial-accounts" class={buttonVariants({ variant: 'ghost', size: 'sm' })}>{t('dashboard.balances.accounts')}</Link>
            {/snippet}
            {#if balances.length}
                <ul class="flex flex-col border-t">
                    {#each balances as balance (balance.id)}
                        <li class="flex flex-col gap-0.5 border-b px-5 py-3">
                            <div class="flex items-baseline justify-between gap-3">
                                <span class="truncate text-sm font-medium">{balance.name}</span>
                                <Money amount={balance.calculated} currency={balance.currency} class="text-sm" />
                            </div>
                            {#if balance.confirmed !== null}
                                <span class="text-xs text-muted-foreground">
                                    {balance.confirmed_at
                                        ? t('dashboard.balances.bank_showed_on', {
                                              amount: money(balance.confirmed, balance.currency),
                                              date: dateTime(balance.confirmed_at),
                                          })
                                        : t('dashboard.balances.bank_showed', { amount: money(balance.confirmed, balance.currency) })}
                                </span>
                            {/if}
                        </li>
                    {/each}
                </ul>
                <div class="flex flex-col gap-1 px-5 py-4">
                    {#each balanceTotals as [currency, total] (currency)}
                        <div class="flex items-baseline justify-between gap-3">
                            <span class="text-sm text-subtle">{t('common.total')}</span>
                            <span class="ledger-total"><Money amount={total} {currency} class="text-lg font-medium" /></span>
                        </div>
                    {/each}
                </div>
            {:else}
                <EmptyState icon={Landmark} title={t('dashboard.balances.empty_title')}>
                    {t('dashboard.balances.empty_body')}
                    {#snippet action()}
                        <Link href="/financial-accounts/create" class={buttonVariants({ variant: 'outline', size: 'sm' })}>{t('common.add_account')}</Link>
                    {/snippet}
                </EmptyState>
            {/if}
        </Panel>
    </div>

    <div class="grid gap-6 lg:grid-cols-3">
        <Panel title={t('dashboard.latest.title')} description={t('dashboard.latest.description', { period: named })} flush class="lg:col-span-2">
            {#snippet actions()}
                <Link href="/transactions?from={period.start}&to={period.end}" class={buttonVariants({ variant: 'ghost', size: 'sm' })}>
                    {t('dashboard.latest.all')}<ChevronRight />
                </Link>
            {/snippet}
            {#if recent.length}
                <ul class="flex flex-col border-t">
                    {#each recent as transaction (transaction.id)}
                        {@const category = transaction.category_id ? categoryById.get(transaction.category_id) : undefined}
                        <li>
                            <Link
                                href={`/transactions/${transaction.id}/edit`}
                                class={[
                                    'flex min-h-14 items-center gap-4 border-b px-5 py-2.5 transition-colors duration-150 outline-none last:border-b-0 hover:bg-muted/60 focus-visible:bg-muted/60',
                                    EDGE,
                                    kindEdge[transaction.kind],
                                    transaction.status === 'reversed' && 'before:opacity-30',
                                ]}
                            >
                                <span class="size-2 shrink-0 rounded-full" style:background-color={category?.color ?? UNCATEGORIZED}></span>
                                <div class="flex min-w-0 flex-1 flex-col">
                                    <span class="truncate text-sm font-medium">{transaction.description}</span>
                                    <span class="truncate text-xs text-muted-foreground">
                                        {dayLabel(transaction.occurred_at)}, {time(transaction.occurred_at)}{category ? ` · ${category.name}` : ''}
                                    </span>
                                </div>
                                {#if transaction.status !== 'confirmed'}
                                    <Tag tone={transaction.status === 'pending' ? 'warning' : 'neutral'}>{t(`enums.transaction_status.${transaction.status}`)}</Tag>
                                {/if}
                                <Money amount={transaction.amount} currency={transaction.currency} direction={direction[transaction.kind]} class="text-sm" />
                            </Link>
                        </li>
                    {/each}
                </ul>
            {:else}
                <EmptyState icon={ArrowLeftRight} title={t('dashboard.latest.empty_title', { period: named })}>
                    {t('dashboard.latest.empty_body')}
                </EmptyState>
            {/if}
        </Panel>

        <Panel title={t('dashboard.gmail.title')} description={t('dashboard.gmail.description')}>
            {#snippet actions()}
                <Link href="/integrations" class={buttonVariants({ variant: 'ghost', size: 'sm' })}>{t('dashboard.gmail.manage')}</Link>
            {/snippet}
            {#each integrations as integration (integration.id)}
                <div class="flex flex-col gap-1.5">
                    <div class="flex items-center justify-between gap-2">
                        <span class="truncate text-sm">{integration.email}</span>
                        <Tag tone={integrationTone[integration.status]} dot>{t(`enums.integration_status.${integration.status}`)}</Tag>
                    </div>
                    <span class="text-xs text-muted-foreground">
                        {integration.last_synced_at ? t('common.last_synced', { ago: ago(integration.last_synced_at) }) : t('common.not_synced')}
                    </span>
                    {#if integration.last_error}
                        <span class="text-xs text-negative">{integration.last_error}</span>
                    {/if}
                </div>
            {:else}
                <EmptyState icon={RefreshCw} title={t('dashboard.gmail.empty_title')}>
                    {t('dashboard.gmail.empty_body')}
                    {#snippet action()}
                        <Link href="/integrations" class={buttonVariants({ variant: 'outline', size: 'sm' })}>{t('common.connect_gmail')}</Link>
                    {/snippet}
                </EmptyState>
            {/each}
        </Panel>
    </div>
</AppLayout>
