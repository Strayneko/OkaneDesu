<script lang="ts">
    import { t } from '@/lib/i18n';
    import { Form, page, router } from '@inertiajs/svelte';
    import Pencil from '@lucide/svelte/icons/pencil';
    import Plus from '@lucide/svelte/icons/plus';
    import Tags from '@lucide/svelte/icons/tags';
    import Trash from '@lucide/svelte/icons/trash-2';
    import ConfirmDialog from '@/components/ConfirmDialog.svelte';
    import EmptyState from '@/components/EmptyState.svelte';
    import Field from '@/components/Field.svelte';
    import Notice from '@/components/Notice.svelte';
    import PageHeader from '@/components/PageHeader.svelte';
    import Panel from '@/components/Panel.svelte';
    import { Button } from '@/components/ui/button';
    import * as Dialog from '@/components/ui/dialog';
    import { Input } from '@/components/ui/input';
    import SelectInput from '@/components/SelectInput.svelte';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import type { Category, CategoryKind } from '@/types';

    interface Props {
        categories: Category[];
    }

    let { categories }: Props = $props();

    /** null: closed, 'new': creating, a category: editing it */
    let editing = $state<Category | 'new' | null>(null);
    let deleting = $state<Category | null>(null);

    const deleteError = $derived((page.props.errors as Record<string, string> | undefined)?.category);
    const kinds: CategoryKind[] = ['expense', 'income'];
    const current = $derived(editing === 'new' ? null : editing);
</script>

<AppLayout>
    <PageHeader guide="categories" title={t('categories.title')} description={t('categories.description')}>
        {#snippet actions()}
            <Button onclick={() => (editing = 'new')} data-tour="categories.add"><Plus />{t('categories.new')}</Button>
        {/snippet}
    </PageHeader>

    {#if deleteError}<Notice tone="negative">{deleteError}</Notice>{/if}

    <div class="grid items-start gap-6 lg:grid-cols-2">
        {#each kinds as kind (kind)}
            {@const rows = categories.filter((category) => category.kind === kind)}
            <Panel title={t(`categories.groups.${kind}.title`)} description={t(`categories.groups.${kind}.description`)} flush data-tour="categories.groups">
                {#if rows.length}
                    <ul class="border-t">
                        {#each rows as category (category.id)}
                            <li class="group flex h-11 items-center gap-3 border-b px-5 last:border-b-0">
                                <span class="size-2.5 shrink-0 rounded-full" style:background-color={category.color ?? 'var(--chart-4)'}></span>
                                <span class="min-w-0 flex-1 truncate text-sm">{category.name}</span>
                                <div class="flex gap-0.5 opacity-100 transition-opacity duration-150 md:opacity-0 md:group-focus-within:opacity-100 md:group-hover:opacity-100 md:group-has-[[data-tour-active]]:opacity-100">
                                    <Button variant="ghost" size="icon-sm" aria-label={t('categories.edit', { name: category.name })} onclick={() => (editing = category)}>
                                        <Pencil />
                                    </Button>
                                    <Button variant="ghost" size="icon-sm" aria-label={t('categories.delete', { name: category.name })} onclick={() => (deleting = category)} data-tour="categories.delete">
                                        <Trash />
                                    </Button>
                                </div>
                            </li>
                        {/each}
                    </ul>
                {:else}
                    <EmptyState icon={Tags} title={t(`categories.groups.${kind}.empty`)} />
                {/if}
            </Panel>
        {/each}
    </div>
</AppLayout>

<Dialog.Root open={editing !== null} onOpenChange={(open) => !open && (editing = null)}>
    <Dialog.Content>
        <Dialog.Header>
            <Dialog.Title>{current ? t('categories.edit', { name: current.name }) : t('categories.new')}</Dialog.Title>
        </Dialog.Header>
        {#if editing !== null}
            <Form
                action={current ? `/categories/${current.id}` : '/categories'}
                method={current ? 'put' : 'post'}
                options={{ preserveScroll: true }}
                onSuccess={() => (editing = null)}
                class="flex flex-col gap-6"
            >
                {#snippet children({ errors, processing })}
                    <div class="grid gap-4 sm:grid-cols-[1fr_4.5rem]">
                        <Field id="name" label={t('common.name')} required error={errors.name}>
                            <Input id="name" name="name" value={current?.name ?? ''} required />
                        </Field>
                        <Field id="color" label={t('categories.colour')} error={errors.color}>
                            <Input id="color" name="color" type="color" value={current?.color ?? '#737373'} class="cursor-pointer p-1" />
                        </Field>
                    </div>
                    <Field id="kind" label={t('categories.used_for')} required error={errors.kind}>
                        <SelectInput
                            id="kind"
                            name="kind"
                            value={current?.kind ?? 'expense'}
                            items={kinds.map((kind) => ({ value: kind, label: t(`categories.groups.${kind}.title`) }))}
                            class="w-full"
                        />
                    </Field>
                    <Dialog.Footer>
                        <Button variant="ghost" onclick={() => (editing = null)}>{t('common.cancel')}</Button>
                        <Button type="submit" disabled={processing}>{current ? t('common.save_changes') : t('categories.add')}</Button>
                    </Dialog.Footer>
                {/snippet}
            </Form>
        {/if}
    </Dialog.Content>
</Dialog.Root>

<ConfirmDialog
    open={deleting !== null}
    title={t('categories.delete_title', { name: deleting?.name ?? '' })}
    description={t('categories.delete_body')}
    confirmLabel={t('categories.delete_confirm')}
    onConfirm={() => {
        if (deleting) router.delete(`/categories/${deleting.id}`, { preserveScroll: true, onFinish: () => (deleting = null) });
    }}
    onCancel={() => (deleting = null)}
/>
