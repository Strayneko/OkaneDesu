<script lang="ts">
    import { t } from '@/lib/i18n';
    import { Link, router } from '@inertiajs/svelte';
    import PiggyBank from '@lucide/svelte/icons/piggy-bank';
    import Plus from '@lucide/svelte/icons/plus';
    import ConfirmDialog from '@/components/ConfirmDialog.svelte';
    import EmptyState from '@/components/EmptyState.svelte';
    import Notice from '@/components/Notice.svelte';
    import Money from '@/components/Money.svelte';
    import PageHeader from '@/components/PageHeader.svelte';
    import Panel from '@/components/Panel.svelte';
    import Tag from '@/components/Tag.svelte';
    import { Button, buttonVariants } from '@/components/ui/button';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { DATE_LOCALE, money } from '@/lib/format';
    import { cn } from '@/lib/utils';
    import type { BudgetSummary, Category } from '@/types';

    interface Props {
        budgets: BudgetSummary[];
        categories: Category[];
        today: string;
    }

    let { budgets, categories, today }: Props = $props();

    let deleting = $state<BudgetSummary | null>(null);

    const category = $derived(new Map(categories.map((category) => [category.id, category])));
    const day = new Intl.DateTimeFormat(DATE_LOCALE, { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' });
    const period = (budget: BudgetSummary) => `${day.format(new Date(budget.period_start))} – ${day.format(new Date(budget.period_end))}`;
    const sum = (values: string[]) => values.reduce((total, value) => total + Number(value), 0);

    function fill(spent: number, limit: number) {
        const ratio = limit > 0 ? spent / limit : spent > 0 ? 1 : 0;
        return {
            width: `${Math.min(ratio, 1) * 100}%`,
            tone: ratio > 1 ? 'bg-negative' : ratio >= 0.9 ? 'bg-warning' : 'bg-muted-foreground',
        };
    }
</script>

{#snippet meter(spent: number, limit: number, currency: string)}
    {@const { width, tone } = fill(spent, limit)}
    <div class="flex items-center gap-3">
        <div class="h-1.5 flex-1 overflow-hidden rounded-full bg-muted" role="presentation">
            <div class={cn('h-full rounded-full', tone)} style:width></div>
        </div>
        <span class={cn('w-36 shrink-0 text-right text-xs tabular-nums', spent > limit ? 'text-negative' : 'text-muted-foreground')}>
            {spent > limit ? t('budgets.over', { amount: money(spent - limit, currency) }) : t('budgets.left', { amount: money(limit - spent, currency) })}
        </span>
    </div>
{/snippet}

<AppLayout>
    <div class="flex flex-col gap-8">
        <PageHeader guide="budgets" title={t('budgets.title')} description={t('budgets.description')}>
            {#snippet actions()}
                <Link href="/budgets/create" class={buttonVariants()} data-tour="budgets.add"><Plus />{t('budgets.new')}</Link>
            {/snippet}
        </PageHeader>

        {#if budgets.length === 0}
            <Panel>
                <EmptyState icon={PiggyBank} title={t('budgets.empty_title')}>
                    {t('budgets.empty_body')}
                    {#snippet action()}
                        <Link href="/budgets/create" class={buttonVariants({ variant: 'outline' })}><Plus />{t('budgets.new')}</Link>
                    {/snippet}
                </EmptyState>
            </Panel>
        {/if}

        {#each budgets as budget (budget.id)}
            {@const spent = sum(budget.lines.map((line) => line.spent))}
            {@const limit = sum(budget.lines.map((line) => line.limit))}
            <Panel title={budget.name} description={period(budget)}>
                {#snippet actions()}
                    {#if budget.period_start <= today && today <= budget.period_end}<Tag tone="stamp">{t('budgets.current')}</Tag>{/if}
                    <Link href={`/budgets/${budget.id}/edit`} class={buttonVariants({ variant: 'ghost', size: 'sm' })}>{t('budgets.edit')}</Link>
                    <Button variant="ghost" size="sm" onclick={() => (deleting = budget)}>{t('budgets.delete')}</Button>
                {/snippet}

                <div class="flex flex-col gap-3">
                    <div class="flex items-baseline justify-between gap-4">
                        <span class="text-sm text-subtle">{t('budgets.total')}</span>
                        <span class="flex items-baseline gap-1.5">
                            <span class="ledger-total"><Money amount={spent} currency={budget.currency} class="text-lg font-medium" /></span>
                            <span class="text-sm text-muted-foreground">{t('budgets.spent_of', { limit: money(limit, budget.currency) })}</span>
                        </span>
                    </div>
                    {@render meter(spent, limit, budget.currency)}
                    {#if budget.unconverted.length}
                        <Notice tone="warning">
                            {t('budgets.unconverted', {
                                amounts: budget.unconverted.map((item) => money(item.amount, item.currency)).join(', '),
                            })}
                        </Notice>
                    {/if}
                </div>

                <ul class="-mx-5 -mb-5 divide-y border-t">
                    {#each budget.lines as line (line.category_id)}
                        {@const cat = category.get(line.category_id)}
                        <li class="flex flex-col gap-2 px-5 py-3" data-tour="budgets.progress">
                            <div class="flex items-baseline justify-between gap-4 text-sm">
                                <span class="flex min-w-0 items-center gap-2">
                                    <span class="size-2 shrink-0 rounded-full bg-muted-foreground" style:background-color={cat?.color}></span>
                                    <span class="truncate">{cat?.name}</span>
                                </span>
                                <span class="flex shrink-0 items-baseline gap-1.5">
                                    <Money amount={line.spent} currency={budget.currency} />
                                    <span class="text-xs text-muted-foreground">{t('budgets.spent_of', { limit: money(line.limit, budget.currency) })}</span>
                                </span>
                            </div>
                            {@render meter(Number(line.spent), Number(line.limit), budget.currency)}
                        </li>
                    {/each}
                </ul>
            </Panel>
        {/each}
    </div>
</AppLayout>

<ConfirmDialog
    open={deleting !== null}
    title={t('budgets.delete_title', { name: deleting?.name ?? '' })}
    description={t('budgets.delete_body')}
    confirmLabel={t('budgets.delete_confirm')}
    onConfirm={() => deleting && router.delete(`/budgets/${deleting.id}`, { onFinish: () => (deleting = null) })}
    onCancel={() => (deleting = null)}
/>
