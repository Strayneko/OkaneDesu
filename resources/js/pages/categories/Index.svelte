<script lang="ts">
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
    import * as NativeSelect from '@/components/ui/native-select';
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
    const groups: { kind: CategoryKind; title: string; description: string }[] = [
        { kind: 'expense', title: 'Spending', description: 'Where money goes' },
        { kind: 'income', title: 'Income', description: 'Where money comes from' },
    ];
    const current = $derived(editing === 'new' ? null : editing);
</script>

<AppLayout>
    <PageHeader title="Categories" description="Group transactions so the overview can show where your money goes. Rules fill them in automatically.">
        {#snippet actions()}
            <Button onclick={() => (editing = 'new')}><Plus />New category</Button>
        {/snippet}
    </PageHeader>

    {#if deleteError}<Notice tone="negative">{deleteError}</Notice>{/if}

    <div class="grid items-start gap-6 lg:grid-cols-2">
        {#each groups as group (group.kind)}
            {@const rows = categories.filter((category) => category.kind === group.kind)}
            <Panel title={group.title} description={group.description} flush>
                {#if rows.length}
                    <ul class="border-t">
                        {#each rows as category (category.id)}
                            <li class="group flex h-11 items-center gap-3 border-b px-5 last:border-b-0">
                                <span class="size-2.5 shrink-0 rounded-full" style:background-color={category.color ?? 'var(--chart-4)'}></span>
                                <span class="min-w-0 flex-1 truncate text-sm">{category.name}</span>
                                <div class="flex gap-0.5 opacity-100 transition-opacity duration-150 md:opacity-0 md:group-focus-within:opacity-100 md:group-hover:opacity-100">
                                    <Button variant="ghost" size="icon-sm" aria-label="Edit {category.name}" onclick={() => (editing = category)}>
                                        <Pencil />
                                    </Button>
                                    <Button variant="ghost" size="icon-sm" aria-label="Delete {category.name}" onclick={() => (deleting = category)}>
                                        <Trash />
                                    </Button>
                                </div>
                            </li>
                        {/each}
                    </ul>
                {:else}
                    <EmptyState icon={Tags} title="No {group.title.toLowerCase()} categories" />
                {/if}
            </Panel>
        {/each}
    </div>
</AppLayout>

<Dialog.Root open={editing !== null} onOpenChange={(open) => !open && (editing = null)}>
    <Dialog.Content>
        <Dialog.Header>
            <Dialog.Title>{current ? `Edit ${current.name}` : 'New category'}</Dialog.Title>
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
                        <Field id="name" label="Name" error={errors.name}>
                            <Input id="name" name="name" value={current?.name ?? ''} required />
                        </Field>
                        <Field id="color" label="Colour" error={errors.color}>
                            <Input id="color" name="color" type="color" value={current?.color ?? '#737373'} class="cursor-pointer p-1" />
                        </Field>
                    </div>
                    <Field id="kind" label="Used for" error={errors.kind}>
                        <NativeSelect.Root id="kind" name="kind" value={current?.kind ?? 'expense'} class="w-full">
                            <NativeSelect.Option value="expense">Spending</NativeSelect.Option>
                            <NativeSelect.Option value="income">Income</NativeSelect.Option>
                        </NativeSelect.Root>
                    </Field>
                    <Dialog.Footer>
                        <Button variant="ghost" onclick={() => (editing = null)}>Cancel</Button>
                        <Button type="submit" disabled={processing}>{current ? 'Save changes' : 'Add category'}</Button>
                    </Dialog.Footer>
                {/snippet}
            </Form>
        {/if}
    </Dialog.Content>
</Dialog.Root>

<ConfirmDialog
    open={deleting !== null}
    title="Delete {deleting?.name}?"
    description="This can't be undone. A category that transactions or rules still use can't be deleted."
    confirmLabel="Delete category"
    onConfirm={() => {
        if (deleting) router.delete(`/categories/${deleting.id}`, { preserveScroll: true, onFinish: () => (deleting = null) });
    }}
    onCancel={() => (deleting = null)}
/>
