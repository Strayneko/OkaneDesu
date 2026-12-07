<script lang="ts">
    import { tick } from 'svelte';
    import { t } from '@/lib/i18n';
    import { Form, Link, router } from '@inertiajs/svelte';
    import ArrowLeft from '@lucide/svelte/icons/arrow-left';
    import Plus from '@lucide/svelte/icons/plus';
    import X from '@lucide/svelte/icons/x';
    import ConfirmDialog from '@/components/ConfirmDialog.svelte';
    import DateRangePicker from '@/components/DateRangePicker.svelte';
    import Field from '@/components/Field.svelte';
    import Money from '@/components/Money.svelte';
    import Notice from '@/components/Notice.svelte';
    import PageHeader from '@/components/PageHeader.svelte';
    import { Button, buttonVariants } from '@/components/ui/button';
    import * as DropdownMenu from '@/components/ui/dropdown-menu';
    import { Input } from '@/components/ui/input';
    import SelectInput from '@/components/SelectInput.svelte';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { TIMEZONE } from '@/lib/format';
    import { cn } from '@/lib/utils';
    import { endOfMonth, startOfMonth, today } from '@internationalized/date';
    import type { Budget, BudgetLimit, Category } from '@/types';

    interface Props {
        budget: Budget | null;
        limits: BudgetLimit[];
        categories: Category[];
        /** The currencies of the user's accounts */
        currencies: string[];
    }

    let { budget, limits, categories, currencies }: Props = $props();

    let confirming = $state(false);
    // svelte-ignore state_referenced_locally
    let currency = $state(budget?.currency ?? currencies[0] ?? 'IDR');

    const now = today(TIMEZONE);
    const categoryById = $derived(new Map(categories.map((category) => [category.id, category])));
    // svelte-ignore state_referenced_locally
    let rows = $state<{ category_id: number; amount: string }[]>(
        limits.length
            ? limits.map((limit) => ({ category_id: limit.category_id, amount: String(Number(limit.amount_limit)) }))
            : categories.slice(0, 1).map((category) => ({ category_id: category.id, amount: '' })),
    );
    const total = $derived(rows.reduce((sum, row) => sum + (Number(row.amount) || 0), 0));

    async function add(id: number) {
        rows = [...rows, { category_id: id, amount: '' }];
        await tick();
        document.getElementById(`limit-${id}`)?.focus();
    }

    const remaining = $derived(categories.filter((category) => !rows.some((row) => row.category_id === category.id)));
</script>

<AppLayout>
    <PageHeader guide="budget_form" title={budget ? t('budget_form.edit_title', { name: budget.name }) : t('budget_form.new_title')} description={t('budget_form.description')}>
        {#snippet back()}
            <Link href="/budgets" class="inline-flex items-center gap-1.5 text-sm text-subtle transition-colors duration-150 hover:text-foreground">
                <ArrowLeft class="size-4" />{t('budget_form.back')}
            </Link>
        {/snippet}
    </PageHeader>

    <Form action={budget ? `/budgets/${budget.id}` : '/budgets'} method={budget ? 'put' : 'post'} class="flex max-w-2xl flex-col gap-8 rounded-xl border bg-card p-5 sm:p-6">
        {#snippet children({ errors, processing })}
            <fieldset class="flex flex-col gap-4" data-tour="budget_form.period">
                <legend class="mb-4 text-[15px] font-medium">{t('budget_form.budget_legend')}</legend>
                <div class="grid gap-4 sm:grid-cols-2">
                    <Field id="name" label={t('common.name')} required error={errors.name}>
                        <Input id="name" name="name" value={budget?.name ?? ''} placeholder={t('budget_form.name_placeholder')} required />
                    </Field>
                    <Field id="period" label={t('budget_form.period')} required error={errors.period_start ?? errors.period_end}>
                        <DateRangePicker
                            from={budget?.period_start ?? startOfMonth(now).toString()}
                            to={budget?.period_end ?? endOfMonth(now).toString()}
                            fromName="period_start"
                            toName="period_end"
                            future
                        />
                    </Field>
                    <Field id="currency" label={t('budget_form.currency')} required hint={t('budget_form.currency_hint')} error={errors.currency}>
                        <SelectInput
                            id="currency"
                            name="currency"
                            bind:value={currency}
                            items={(currencies.length ? currencies : ['IDR']).map((code) => ({ value: code, label: code }))}
                            class="w-full"
                            required
                        />
                    </Field>
                </div>
            </fieldset>

            <fieldset class="flex flex-col gap-4" data-tour="budget_form.limits">
                <legend class="mb-4 text-[15px] font-medium">{t('budget_form.limits_legend')}<span class="ml-0.5 text-muted-foreground" aria-hidden="true">*</span></legend>
                {#if errors.limits}<Notice tone="negative">{errors.limits}</Notice>{/if}
                {#if categories.length === 0}
                    <Notice tone="warning">{t('budget_form.no_categories')}</Notice>
                {/if}
                <div class="flex flex-col rounded-lg border">
                    {#if rows.length}
                        <ul class="divide-y">
                            {#each rows as row, index (row.category_id)}
                                {@const category = categoryById.get(row.category_id)}
                                {@const error = errors[`limits.${index}.amount`]}
                                <li class="flex flex-col gap-1 py-2 pr-2 pl-4">
                                    <input type="hidden" name={`limits[${index}][category_id]`} value={row.category_id} />
                                    <div class="flex items-center gap-3">
                                        <label for={`limit-${row.category_id}`} class="flex min-w-0 flex-1 items-center gap-2 text-sm">
                                            <span class="size-2 shrink-0 rounded-full bg-muted-foreground" style:background-color={category?.color}></span>
                                            <span class="truncate">{category?.name}</span>
                                        </label>
                                        <div class="relative w-40 sm:w-48">
                                            <span class="pointer-events-none absolute inset-y-0 left-3 flex items-center text-sm text-muted-foreground">Rp</span>
                                            <Input
                                                id={`limit-${row.category_id}`}
                                                name={`limits[${index}][amount]`}
                                                type="number"
                                                step="0.01"
                                                min="0"
                                                inputmode="decimal"
                                                placeholder="0"
                                                bind:value={row.amount}
                                                aria-invalid={Boolean(error)}
                                                class="pl-9 text-right tabular-nums"
                                                required
                                            />
                                        </div>
                                        <Button
                                            type="button"
                                            variant="ghost"
                                            size="icon-sm"
                                            class="text-muted-foreground"
                                            aria-label={t('budget_form.remove_limit', { name: category?.name ?? '' })}
                                            onclick={() => (rows = rows.filter((other) => other !== row))}
                                        >
                                            <X />
                                        </Button>
                                    </div>
                                    {#if error}<p class="pr-10 text-right text-xs text-negative">{error}</p>{/if}
                                </li>
                            {/each}
                        </ul>
                    {/if}
                    <div class={cn('flex items-center justify-between gap-4 py-2 pr-4 pl-2', rows.length && 'border-t bg-muted/40')}>
                        {#if remaining.length}
                            <DropdownMenu.Root>
                                <DropdownMenu.Trigger class={buttonVariants({ variant: 'ghost', size: 'sm' })}>
                                    <Plus />{t('budget_form.add_limit')}
                                </DropdownMenu.Trigger>
                                <DropdownMenu.Content align="start" class="max-h-72 min-w-56 overflow-y-auto">
                                    {#each remaining as category (category.id)}
                                        <DropdownMenu.Item class="whitespace-nowrap" onSelect={() => add(category.id)}>
                                            <span class="size-2 shrink-0 rounded-full bg-muted-foreground" style:background-color={category.color}></span>
                                            {category.name}
                                        </DropdownMenu.Item>
                                    {/each}
                                </DropdownMenu.Content>
                            </DropdownMenu.Root>
                        {:else}
                            <span class="pl-2 text-xs text-muted-foreground">{t('budget_form.all_added')}</span>
                        {/if}
                        {#if rows.length}
                            <span class="flex items-baseline gap-2 text-sm text-subtle">
                                {t('budgets.total')}
                                <span class="ledger-total"><Money amount={total} {currency} class="font-medium text-foreground" /></span>
                            </span>
                        {/if}
                    </div>
                </div>
            </fieldset>

            <div class="flex items-center gap-2 border-t pt-6">
                <Button type="submit" disabled={processing}>{budget ? t('common.save_changes') : t('budget_form.add')}</Button>
                <Link href="/budgets" class={buttonVariants({ variant: 'ghost' })}>{t('common.cancel')}</Link>
                {#if budget}
                    <Button type="button" variant="ghost" class="ml-auto text-negative hover:bg-negative/10 hover:text-negative" onclick={() => (confirming = true)}>
                        {t('budgets.delete')}
                    </Button>
                {/if}
            </div>
        {/snippet}
    </Form>
</AppLayout>

<ConfirmDialog
    open={confirming}
    title={t('budgets.delete_title', { name: budget?.name ?? '' })}
    description={t('budgets.delete_body')}
    confirmLabel={t('budgets.delete_confirm')}
    onConfirm={() => budget && router.delete(`/budgets/${budget.id}`)}
    onCancel={() => (confirming = false)}
/>
