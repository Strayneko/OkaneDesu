<script lang="ts">
    import { t } from '@/lib/i18n';
    import Trans from '@/components/Trans.svelte';
    import { Form, router } from '@inertiajs/svelte';
    import ArrowRight from '@lucide/svelte/icons/arrow-right';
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
    import type { Category, Rule, RuleCondition, RuleField, RuleOperator, TransactionType } from '@/types';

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

    let ruleForm: Form | undefined = $state();
    /** Open while the person confirms the save; `changes` stays null until the count arrives */
    let confirming = $state(false);
    let changes = $state<number | null>(null);
    let confirmed = false;

    /** Saving opens the confirmation instead; its button submits again with `confirmed` set. */
    function beforeSave(): boolean {
        if (confirmed) {
            confirmed = false;
            return true;
        }
        changes = null;
        confirming = true;
        void countChanges();
        return false;
    }

    async function countChanges() {
        if (!ruleForm) return;
        const query = current ? `?rule=${current.id}` : '';
        const xsrf = decodeURIComponent(document.cookie.match(/(?:^|; )XSRF-TOKEN=([^;]*)/)?.[1] ?? '');
        const response = await fetch(`/transaction-rule-previews${query}`, {
            method: 'POST',
            headers: { Accept: 'application/json', 'Content-Type': 'application/json', 'X-XSRF-TOKEN': xsrf },
            body: JSON.stringify(ruleForm.getData()),
        }).catch(() => null);
        if (!confirming) return;
        if (response?.ok) {
            changes = ((await response.json()) as { count: number }).count;
        } else {
            // Invalid input: submit anyway, so the form shows the errors.
            save();
        }
    }

    function save() {
        confirming = false;
        confirmed = true;
        ruleForm?.submit();
    }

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
        set_type: '' as TransactionType | '',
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
            set_type: from?.set_type ?? '',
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
    const fields: RuleField[] = ['counterparty', 'description', 'sender'];
    const operators: RuleOperator[] = ['contains', 'equals', 'starts_with'];
    const types: TransactionType[] = ['expense', 'income', 'transfer'];
</script>

{#snippet sentence(groups: { conditions: RuleCondition[] }[], chip: string)}
    {t('rules.sentence.if')}
    {#each groups as group, g (g)}
        {@const paren = groups.length > 1 && group.conditions.length > 1}
        {#each group.conditions as condition, c (c)}
            {#if g > 0 && c === 0}{' '}<span class="font-medium text-foreground">{t('rules.sentence.or')}</span>{/if}
            {#if c > 0}{' '}<span class="font-medium text-foreground">{t('rules.sentence.and')}</span>{/if}
            {' '}{paren && c === 0 ? '(' : ''}{t(`rules.sentence.field.${condition.field}`)}
            {t(`rules.sentence.operator.${condition.operator}`)}
            <span class={['rounded-md px-1.5 py-0.5 font-mono text-xs text-foreground', chip]}>{condition.value || '…'}</span
            >{paren && c === group.conditions.length - 1 ? ')' : ''}
        {/each}
    {/each}
{/snippet}

<AppLayout>
    <PageHeader guide="rules"
        title={t('rules.title')}
        description={t('rules.description')}
    >
        {#snippet actions()}
            <Button onclick={() => open('new')}><Plus />{t('rules.new')}</Button>
        {/snippet}
    </PageHeader>

    {#if rules.length}
        <ol class="overflow-hidden rounded-xl border bg-card">
            {#each rules as rule (rule.id)}
                {@const category = categoryById.get(rule.category_id)}
                {@const name = category?.name ?? t('rules.missing_category')}
                <li class="group flex min-h-14 items-center gap-4 border-b px-5 py-3 last:border-b-0">
                    <span class="w-10 shrink-0 font-mono text-xs text-muted-foreground tabular-nums" title={t('common.priority')}>{rule.priority}</span>
                    <div class={['flex min-w-0 flex-1 flex-col gap-2 md:flex-row md:items-center md:gap-4', !rule.active && 'opacity-50']}>
                        <p class="min-w-0 flex-1 text-sm leading-6 text-subtle">
                            {@render sentence(rule.condition_groups, 'bg-muted')}
                        </p>
                        <span class="flex shrink-0 items-center gap-2" title={name}>
                            <ArrowRight class="size-3.5 text-muted-foreground" aria-hidden="true" />
                            <Tag class="max-w-48 border text-foreground">
                                <span class="size-2 shrink-0 rounded-full" style:background-color={category?.color ?? 'var(--chart-4)'}></span>
                                <span class="truncate">{name}</span>
                            </Tag>
                        </span>
                    </div>
                    <div class="flex shrink-0 items-center gap-2">
                        {#if rule.transaction_type}<Tag>{t(`rules.type_only.${rule.transaction_type}`)}</Tag>{/if}
                        {#if rule.set_type}<Tag>{t(`rules.type_set.${rule.set_type}`)}</Tag>{/if}
                        {#if !rule.active}<Tag tone="warning">{t('rules.paused')}</Tag>{/if}
                        <div class="flex gap-0.5 transition-opacity duration-150 md:opacity-0 md:group-focus-within:opacity-100 md:group-hover:opacity-100">
                            <Button variant="ghost" size="icon-sm" aria-label={t('rules.edit')} onclick={() => open(rule)}><Pencil /></Button>
                            <Button variant="ghost" size="icon-sm" aria-label={t('rules.delete')} onclick={() => (deleting = rule)}><Trash /></Button>
                        </div>
                    </div>
                </li>
            {/each}
        </ol>
    {:else}
        <div class="rounded-xl border bg-card">
            <EmptyState icon={ListFilter} title={t('rules.empty_title')}>
                {t('rules.empty_body')}
                {#snippet action()}
                    <Button variant="outline" size="sm" onclick={() => open('new')}>{t('rules.add')}</Button>
                {/snippet}
            </EmptyState>
        </div>
    {/if}
</AppLayout>

<Dialog.Root open={editing !== null} onOpenChange={(open) => !open && (editing = null)}>
    <Dialog.Content class="sm:max-w-2xl">
        <Dialog.Header>
            <Dialog.Title>{current ? t('rules.edit') : t('rules.new')}</Dialog.Title>
            <Dialog.Description>{t('rules.dialog_description')}</Dialog.Description>
        </Dialog.Header>
        {#if editing !== null}
            {@const selectedCategory = categoryById.get(Number(draft.category_id))}
            <Form
                bind:this={ruleForm}
                onBefore={beforeSave}
                action={current ? `/transaction-rules/${current.id}` : '/transaction-rules'}
                method={current ? 'put' : 'post'}
                options={{ preserveScroll: true }}
                onSuccess={() => (editing = null)}
                class="flex flex-col gap-6"
            >
                {#snippet children({ errors, processing })}
                    <fieldset class="flex flex-col gap-3">
                        <legend class="sr-only">{t('rules.when')}</legend>
                        <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
                            <span class="text-sm font-medium" aria-hidden="true">{t('rules.when')}</span>
                            <label class="flex items-center gap-2 text-sm text-subtle">
                                {t('rules.only_for')}
                                <NativeSelect.Root name="transaction_type" bind:value={draft.transaction_type} size="sm">
                                    <NativeSelect.Option value="">{t('rules.any_transaction')}</NativeSelect.Option>
                                    {#each types as type (type)}
                                        <NativeSelect.Option value={type}>{t(`rules.types.${type}`)}</NativeSelect.Option>
                                    {/each}
                                </NativeSelect.Root>
                            </label>
                        </div>
                        {#if errors.transaction_type}
                            <p class="text-xs text-negative">{errors.transaction_type}</p>
                        {/if}

                        {#each draft.groups as group, g (group.key)}
                            {#if g > 0}
                                <div class="flex items-center gap-3 text-xs font-medium text-muted-foreground" aria-hidden="true">
                                    <span class="h-px flex-1 bg-border"></span>{t('rules.sentence.or')}<span class="h-px flex-1 bg-border"></span>
                                </div>
                            {/if}
                            <div class="flex flex-col gap-2 rounded-lg border p-3" role="group" aria-label={t('rules.group_label', { number: g + 1 })}>
                                <div class="hidden grid-cols-[9rem_8rem_minmax(0,1fr)_2rem] gap-2 text-xs text-muted-foreground sm:grid" aria-hidden="true">
                                    <span>{t('rules.field')}</span><span>{t('rules.match')}</span><span>{t('rules.text')}</span>
                                </div>
                                {#each group.conditions as condition, c (condition.key)}
                                    {@const path = `condition_groups.${g}.conditions.${c}`}
                                    {@const name = `condition_groups[${g}][conditions][${c}]`}
                                    {#if c > 0}
                                        <span class="text-xs font-medium text-muted-foreground">{t('rules.sentence.and')}</span>
                                    {/if}
                                    <div class="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)_2rem] gap-2 sm:grid-cols-[9rem_8rem_minmax(0,1fr)_2rem]">
                                        <NativeSelect.Root name={`${name}[field]`} bind:value={condition.field} aria-label={t('rules.field')} class="w-full">
                                            {#each fields as field (field)}
                                                <NativeSelect.Option value={field}>{t(`rules.fields.${field}`)}</NativeSelect.Option>
                                            {/each}
                                        </NativeSelect.Root>
                                        <NativeSelect.Root
                                            name={`${name}[operator]`}
                                            bind:value={condition.operator}
                                            aria-label={t('rules.match')}
                                            class="col-span-2 w-full sm:col-span-1"
                                        >
                                            {#each operators as operator (operator)}
                                                <NativeSelect.Option value={operator}>{t(`rules.operators.${operator}`)}</NativeSelect.Option>
                                            {/each}
                                        </NativeSelect.Root>
                                        <div class="col-span-2 sm:col-span-1">
                                            <SuggestInput
                                                id={`condition-${condition.key}-value`}
                                                name={`${name}[value]`}
                                                label={t('rules.text')}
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
                                            aria-label={t('rules.remove_condition')}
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
                                        <Plus />{t('rules.and_condition')}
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
                                <Plus />{t('rules.or_group')}
                            </Button>
                        </div>
                        {#if errors.condition_groups}
                            <p class="text-xs text-negative">{errors.condition_groups}</p>
                        {/if}
                    </fieldset>

                    <fieldset class="flex flex-col gap-3 border-t pt-5">
                        <legend class="contents text-sm font-medium">{t('rules.then')}</legend>
                        <div class="grid gap-4 sm:grid-cols-2">
                            <Field id="category_id" label={t('rules.set_category')} required error={errors.category_id}>
                                <NativeSelect.Root id="category_id" name="category_id" bind:value={draft.category_id} class="w-full">
                                    {#each categories as option (option.id)}
                                        <NativeSelect.Option value={String(option.id)}>{option.name}</NativeSelect.Option>
                                    {/each}
                                </NativeSelect.Root>
                            </Field>
                            <Field id="set_type" label={t('rules.set_type')} error={errors.set_type}>
                                <NativeSelect.Root id="set_type" name="set_type" bind:value={draft.set_type} class="w-full">
                                    <NativeSelect.Option value="">{t('rules.keep_type')}</NativeSelect.Option>
                                    {#each types as type (type)}
                                        <NativeSelect.Option value={type}>{t(`rules.types.${type}`)}</NativeSelect.Option>
                                    {/each}
                                </NativeSelect.Root>
                            </Field>
                            <Field id="priority" label={t('common.priority')} required hint={t('rules.priority_hint')} error={errors.priority}>
                                <Input id="priority" name="priority" type="number" min="0" value={current?.priority ?? 100} class="font-mono tabular-nums" required />
                            </Field>
                        </div>
                    </fieldset>

                    <p class="rounded-lg bg-muted px-3 py-2.5 text-sm leading-6 text-subtle">
                        <Trans
                            text={draft.transaction_type
                                ? t('rules.preview_with_type', { type: t(`rules.type_noun.${draft.transaction_type}`) })
                                : t('rules.preview')}
                        >
                            {#snippet conditions()}{@render sentence(draft.groups, 'bg-card')}{/snippet}
                            {#snippet category()}
                                <span class="inline-flex items-center gap-1.5 font-medium text-foreground">
                                    <span class="size-2 rounded-full" style:background-color={selectedCategory?.color ?? 'var(--chart-4)'}></span>{selectedCategory?.name ??
                                        t('rules.a_category')}
                                </span>
                            {/snippet}
                        </Trans>
                    </p>

                    <Dialog.Footer class="flex-col items-stretch gap-4 sm:items-center sm:justify-between">
                        <div class="flex items-center gap-2">
                            <Checkbox id="active" name="active" value="1" checked={current?.active ?? true} />
                            <Label for="active" class="font-normal">{t('rules.active')}</Label>
                        </div>
                        <div class="flex flex-col-reverse gap-2 sm:flex-row">
                            <Button variant="ghost" onclick={() => (editing = null)}>{t('common.cancel')}</Button>
                            <Button type="submit" disabled={processing || confirming}>{current ? t('common.save_changes') : t('rules.add')}</Button>
                        </div>
                    </Dialog.Footer>
                {/snippet}
            </Form>
        {/if}
    </Dialog.Content>
</Dialog.Root>

<Dialog.Root open={confirming} onOpenChange={(open) => !open && (confirming = false)}>
    <Dialog.Content class="sm:max-w-md">
        <Dialog.Header>
            <Dialog.Title>{t('rules.apply_title')}</Dialog.Title>
            <Dialog.Description>
                {#if changes === null}
                    {t('rules.apply_checking')}
                {:else if changes === 0}
                    {t('rules.apply_none')}
                {:else}
                    {t('rules.apply_count', { count: changes })}
                {/if}
            </Dialog.Description>
        </Dialog.Header>
        <Dialog.Footer>
            <Button variant="ghost" onclick={() => (confirming = false)}>{t('common.cancel')}</Button>
            <Button disabled={changes === null} onclick={save}>{t('rules.apply_confirm')}</Button>
        </Dialog.Footer>
    </Dialog.Content>
</Dialog.Root>

<ConfirmDialog
    open={deleting !== null}
    title={t('rules.delete_title')}
    description={t('rules.delete_body')}
    confirmLabel={t('rules.delete')}
    onConfirm={() => {
        if (deleting) router.delete(`/transaction-rules/${deleting.id}`, { preserveScroll: true, onFinish: () => (deleting = null) });
    }}
    onCancel={() => (deleting = null)}
/>
