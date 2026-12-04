<script lang="ts">
    import { Form, router } from '@inertiajs/svelte';
    import ListFilter from '@lucide/svelte/icons/list-filter';
    import Pencil from '@lucide/svelte/icons/pencil';
    import Plus from '@lucide/svelte/icons/plus';
    import Trash from '@lucide/svelte/icons/trash-2';
    import X from '@lucide/svelte/icons/x';
    import ConfirmDialog from '@/components/ConfirmDialog.svelte';
    import EmptyState from '@/components/EmptyState.svelte';
    import Field from '@/components/Field.svelte';
    import PageHeader from '@/components/PageHeader.svelte';
    import SuggestInput from '@/components/SuggestInput.svelte';
    import Tag from '@/components/Tag.svelte';
    import { Button } from '@/components/ui/button';
    import { Checkbox } from '@/components/ui/checkbox';
    import * as Dialog from '@/components/ui/dialog';
    import { Input } from '@/components/ui/input';
    import { Label } from '@/components/ui/label';
    import * as NativeSelect from '@/components/ui/native-select';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import type { Category, Rule, RuleCondition, RuleField, TransactionType } from '@/types';

    interface Props {
        rules: Rule[];
        categories: Category[];
        /** Values already in the user's transactions, most used first */
        suggestions: Record<RuleField, string[]>;
    }

    let { rules, categories, suggestions }: Props = $props();

    const MAX_GROUPS = 10;
    const MAX_CONDITIONS = 10;

    /** null: closed, 'new': creating, a rule: editing it */
    let editing = $state<Rule | 'new' | null>(null);
    let deleting = $state<Rule | null>(null);

    type DraftCondition = RuleCondition & { key: number };
    type DraftGroup = { key: number; conditions: DraftCondition[] };
    let nextKey = 0;
    const blankCondition = (): DraftCondition => ({ key: nextKey++, field: 'counterparty', operator: 'contains', value: '' });
    const blankGroup = (): DraftGroup => ({ key: nextKey++, conditions: [blankCondition()] });

    const current = $derived(editing === 'new' ? null : editing);
    let draft = $state({
        groups: [] as DraftGroup[],
        category_id: '',
        transaction_type: '' as TransactionType | '',
    });

    function open(rule: Rule | 'new') {
        const from = rule === 'new' ? null : rule;
        draft = {
            groups: from?.condition_groups.map((group) => ({
                key: nextKey++,
                conditions: group.conditions.map((condition) => ({ ...condition, key: nextKey++ })),
            })) ?? [blankGroup()],
            category_id: String(from?.category_id ?? categories[0]?.id ?? ''),
            transaction_type: from?.transaction_type ?? '',
        };
        editing = rule;
    }

    function removeCondition(group: DraftGroup, key: number) {
        group.conditions = group.conditions.filter((condition) => condition.key !== key);
        // An emptied group goes too, unless it's the last one.
        if (!group.conditions.length) {
            draft.groups = draft.groups.length > 1 ? draft.groups.filter((other) => other.key !== group.key) : [blankGroup()];
        }
    }

    const categoryById = $derived(new Map(categories.map((category) => [category.id, category])));
    const fieldLabel = { counterparty: 'counterparty', description: 'description', sender: 'email sender' };
    const operatorLabel = { contains: 'contains', equals: 'is exactly', starts_with: 'starts with' };
    const typeLabel = { expense: 'Money out only', income: 'Money in only', transfer: 'Transfers only' };
    const typeNoun = { expense: 'money out', income: 'money in', transfer: 'transfers' };
</script>

{#snippet sentence(groups: { conditions: RuleCondition[] }[], chip: string)}
    If
    {#each groups as group, g (g)}
        {@const paren = groups.length > 1 && group.conditions.length > 1}
        {#each group.conditions as condition, c (c)}
            {#if g > 0 && c === 0}{' '}<span class="font-medium text-foreground">or</span>{/if}
            {#if c > 0}{' '}<span class="font-medium text-foreground">and</span>{/if}
            {' '}{paren && c === 0 ? '(' : ''}{fieldLabel[condition.field]}
            {operatorLabel[condition.operator]}
            <span class={['rounded-md px-1.5 py-0.5 font-mono text-xs text-foreground', chip]}>{condition.value || '…'}</span
            >{paren && c === group.conditions.length - 1 ? ')' : ''}
        {/each}
    {/each}
{/snippet}

<AppLayout>
    <PageHeader
        title="Rules"
        description="Rules set the category of new and imported transactions. They run from the lowest priority number up, and the first match wins."
    >
        {#snippet actions()}
            <Button onclick={() => open('new')}><Plus />New rule</Button>
        {/snippet}
    </PageHeader>

    {#if rules.length}
        <ol class="overflow-hidden rounded-xl border bg-card">
            {#each rules as rule (rule.id)}
                {@const category = categoryById.get(rule.category_id)}
                <li class="group flex min-h-14 items-center gap-4 border-b px-5 py-3 last:border-b-0">
                    <span class="w-10 shrink-0 font-mono text-xs text-muted-foreground tabular-nums" title="Priority">{rule.priority}</span>
                    <div class={['flex min-w-0 flex-1 flex-col gap-1.5 md:flex-row md:items-center md:gap-3', !rule.active && 'opacity-50']}>
                        <p class="min-w-0 text-sm leading-6 text-subtle">
                            {@render sentence(rule.condition_groups, 'bg-muted')}
                        </p>
                        <span class="hidden text-muted-foreground md:inline" aria-hidden="true">→</span>
                        <span class="flex items-center gap-2 text-sm font-medium">
                            <span class="size-2 rounded-full" style:background-color={category?.color ?? 'var(--chart-4)'}></span>
                            {category?.name ?? 'Missing category'}
                        </span>
                    </div>
                    <div class="flex shrink-0 items-center gap-2">
                        {#if rule.transaction_type}<Tag>{typeLabel[rule.transaction_type]}</Tag>{/if}
                        {#if !rule.active}<Tag tone="warning">Paused</Tag>{/if}
                        <div class="flex gap-0.5 transition-opacity duration-150 md:opacity-0 md:group-focus-within:opacity-100 md:group-hover:opacity-100">
                            <Button variant="ghost" size="icon-sm" aria-label="Edit rule" onclick={() => open(rule)}><Pencil /></Button>
                            <Button variant="ghost" size="icon-sm" aria-label="Delete rule" onclick={() => (deleting = rule)}><Trash /></Button>
                        </div>
                    </div>
                </li>
            {/each}
        </ol>
    {:else}
        <div class="rounded-xl border bg-card">
            <EmptyState icon={ListFilter} title="No rules yet">
                Add one to categorise transactions automatically, for example: if counterparty contains GOJEK, set Transport.
                {#snippet action()}
                    <Button variant="outline" size="sm" onclick={() => open('new')}>Add rule</Button>
                {/snippet}
            </EmptyState>
        </div>
    {/if}
</AppLayout>

<Dialog.Root open={editing !== null} onOpenChange={(open) => !open && (editing = null)}>
    <Dialog.Content class="sm:max-w-2xl">
        <Dialog.Header>
            <Dialog.Title>{current ? 'Edit rule' : 'New rule'}</Dialog.Title>
            <Dialog.Description>When a transaction matches, it gets this category.</Dialog.Description>
        </Dialog.Header>
        {#if editing !== null}
            {@const category = categoryById.get(Number(draft.category_id))}
            <Form
                action={current ? `/transaction-rules/${current.id}` : '/transaction-rules'}
                method={current ? 'put' : 'post'}
                options={{ preserveScroll: true }}
                onSuccess={() => (editing = null)}
                class="flex flex-col gap-6"
            >
                {#snippet children({ errors, processing })}
                    <fieldset class="flex flex-col gap-3">
                        <legend class="sr-only">When</legend>
                        <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
                            <span class="text-sm font-medium" aria-hidden="true">When</span>
                            <label class="flex items-center gap-2 text-sm text-subtle">
                                Only for
                                <NativeSelect.Root name="transaction_type" bind:value={draft.transaction_type} size="sm">
                                    <NativeSelect.Option value="">Any transaction</NativeSelect.Option>
                                    <NativeSelect.Option value="expense">Money out</NativeSelect.Option>
                                    <NativeSelect.Option value="income">Money in</NativeSelect.Option>
                                    <NativeSelect.Option value="transfer">Transfers</NativeSelect.Option>
                                </NativeSelect.Root>
                            </label>
                        </div>
                        {#if errors.transaction_type}
                            <p class="text-xs text-negative">{errors.transaction_type}</p>
                        {/if}

                        {#each draft.groups as group, g (group.key)}
                            {#if g > 0}
                                <div class="flex items-center gap-3 text-xs font-medium text-muted-foreground" aria-hidden="true">
                                    <span class="h-px flex-1 bg-border"></span>or<span class="h-px flex-1 bg-border"></span>
                                </div>
                            {/if}
                            <div class="flex flex-col gap-2 rounded-lg border p-3" role="group" aria-label={`Group ${g + 1}: all of these`}>
                                <div class="hidden grid-cols-[9rem_8rem_minmax(0,1fr)_2rem] gap-2 text-xs text-muted-foreground sm:grid" aria-hidden="true">
                                    <span>Field</span><span>Match</span><span>Text</span>
                                </div>
                                {#each group.conditions as condition, c (condition.key)}
                                    {@const path = `condition_groups.${g}.conditions.${c}`}
                                    {@const name = `condition_groups[${g}][conditions][${c}]`}
                                    {#if c > 0}
                                        <span class="text-xs font-medium text-muted-foreground">and</span>
                                    {/if}
                                    <div class="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)_2rem] gap-2 sm:grid-cols-[9rem_8rem_minmax(0,1fr)_2rem]">
                                        <NativeSelect.Root name={`${name}[field]`} bind:value={condition.field} aria-label="Field" class="w-full">
                                            <NativeSelect.Option value="counterparty">Counterparty</NativeSelect.Option>
                                            <NativeSelect.Option value="description">Description</NativeSelect.Option>
                                            <NativeSelect.Option value="sender">Email sender</NativeSelect.Option>
                                        </NativeSelect.Root>
                                        <NativeSelect.Root
                                            name={`${name}[operator]`}
                                            bind:value={condition.operator}
                                            aria-label="Match"
                                            class="col-span-2 w-full sm:col-span-1"
                                        >
                                            <NativeSelect.Option value="contains">Contains</NativeSelect.Option>
                                            <NativeSelect.Option value="equals">Is exactly</NativeSelect.Option>
                                            <NativeSelect.Option value="starts_with">Starts with</NativeSelect.Option>
                                        </NativeSelect.Root>
                                        <div class="col-span-2 sm:col-span-1">
                                            <SuggestInput
                                                id={`condition-${condition.key}-value`}
                                                name={`${name}[value]`}
                                                label="Text"
                                                bind:value={condition.value}
                                                suggestions={suggestions[condition.field] ?? []}
                                                placeholder="GOJEK"
                                                class="font-mono"
                                                required
                                            />
                                        </div>
                                        <Button
                                            variant="ghost"
                                            size="icon-sm"
                                            class="self-center text-muted-foreground"
                                            aria-label="Remove condition"
                                            disabled={draft.groups.length === 1 && group.conditions.length === 1}
                                            onclick={() => removeCondition(group, condition.key)}
                                        >
                                            <X />
                                        </Button>
                                    </div>
                                    {#each ['field', 'operator', 'value'] as key (key)}
                                        {#if errors[`${path}.${key}`]}
                                            <p class="text-xs text-negative">{errors[`${path}.${key}`]}</p>
                                        {/if}
                                    {/each}
                                {/each}
                                <div>
                                    <Button
                                        variant="ghost"
                                        size="sm"
                                        class="-ml-2 text-subtle"
                                        disabled={group.conditions.length >= MAX_CONDITIONS}
                                        onclick={() => (group.conditions = [...group.conditions, blankCondition()])}
                                    >
                                        <Plus />And condition
                                    </Button>
                                </div>
                            </div>
                        {/each}
                        <div>
                            <Button
                                variant="outline"
                                size="sm"
                                disabled={draft.groups.length >= MAX_GROUPS}
                                onclick={() => (draft.groups = [...draft.groups, blankGroup()])}
                            >
                                <Plus />Or group
                            </Button>
                        </div>
                        {#if errors.condition_groups}
                            <p class="text-xs text-negative">{errors.condition_groups}</p>
                        {/if}
                    </fieldset>

                    <fieldset class="flex flex-col gap-3 border-t pt-5">
                        <legend class="contents text-sm font-medium">Then</legend>
                        <div class="grid gap-4 sm:grid-cols-2">
                            <Field id="category_id" label="Set category" error={errors.category_id}>
                                <NativeSelect.Root id="category_id" name="category_id" bind:value={draft.category_id} class="w-full">
                                    {#each categories as option (option.id)}
                                        <NativeSelect.Option value={String(option.id)}>{option.name}</NativeSelect.Option>
                                    {/each}
                                </NativeSelect.Root>
                            </Field>
                            <Field id="priority" label="Priority" hint="Lower numbers run first" error={errors.priority}>
                                <Input id="priority" name="priority" type="number" min="0" value={current?.priority ?? 100} class="font-mono tabular-nums" required />
                            </Field>
                        </div>
                    </fieldset>

                    <p class="rounded-lg bg-muted px-3 py-2.5 text-sm leading-6 text-subtle">
                        {@render sentence(draft.groups, 'bg-card')}{#if draft.transaction_type}&nbsp;on {typeNoun[draft.transaction_type]}{/if}, set
                        <span class="inline-flex items-center gap-1.5 font-medium text-foreground">
                            <span class="size-2 rounded-full" style:background-color={category?.color ?? 'var(--chart-4)'}></span>{category?.name ?? 'a category'}
                        </span>
                    </p>

                    <Dialog.Footer class="flex-col items-stretch gap-4 sm:items-center sm:justify-between">
                        <div class="flex items-center gap-2">
                            <Checkbox id="active" name="active" value="1" checked={current?.active ?? true} />
                            <Label for="active" class="font-normal">Rule is active</Label>
                        </div>
                        <div class="flex flex-col-reverse gap-2 sm:flex-row">
                            <Button variant="ghost" onclick={() => (editing = null)}>Cancel</Button>
                            <Button type="submit" disabled={processing}>{current ? 'Save changes' : 'Add rule'}</Button>
                        </div>
                    </Dialog.Footer>
                {/snippet}
            </Form>
        {/if}
    </Dialog.Content>
</Dialog.Root>

<ConfirmDialog
    open={deleting !== null}
    title="Delete this rule?"
    description="Transactions it already categorised keep their category. New ones won't match it."
    confirmLabel="Delete rule"
    onConfirm={() => {
        if (deleting) router.delete(`/transaction-rules/${deleting.id}`, { preserveScroll: true, onFinish: () => (deleting = null) });
    }}
    onCancel={() => (deleting = null)}
/>
