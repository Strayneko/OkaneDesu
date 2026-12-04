<script lang="ts">
    import { Form, page, router } from '@inertiajs/svelte';
    import Field from '@/components/Field.svelte';
    import { Button } from '@/components/ui/button';
    import * as Card from '@/components/ui/card';
    import * as Dialog from '@/components/ui/dialog';
    import { Input } from '@/components/ui/input';
    import * as NativeSelect from '@/components/ui/native-select';
    import * as Table from '@/components/ui/table';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import type { Category } from '@/types';

    interface Props {
        categories: Category[];
    }

    let { categories }: Props = $props();

    let editing = $state<Category | null>(null);
    const deleteError = $derived((page.props.errors as Record<string, string> | undefined)?.category);

    function destroy(category: Category) {
        if (confirm(`Delete ${category.name}?`)) {
            router.delete(`/categories/${category.id}`, { preserveScroll: true });
        }
    }
</script>

{#snippet fields(errors: Record<string, string>, category: Category | null)}
    <div class="grid gap-4 sm:grid-cols-[1fr_10rem_6rem]">
        <Field id="name" label="Name" error={errors.name}>
            <Input id="name" name="name" value={category?.name ?? ''} required />
        </Field>
        <Field id="kind" label="Kind" error={errors.kind}>
            <NativeSelect.Root id="kind" name="kind" value={category?.kind ?? 'expense'} class="w-full">
                <NativeSelect.Option value="expense">Expense</NativeSelect.Option>
                <NativeSelect.Option value="income">Income</NativeSelect.Option>
            </NativeSelect.Root>
        </Field>
        <Field id="color" label="Color" error={errors.color}>
            <Input id="color" name="color" type="color" value={category?.color ?? '#737373'} class="p-1" />
        </Field>
    </div>
{/snippet}

<AppLayout title="Categories">
    <Card.Root>
        <Card.Content>
            <Form action="/categories" method="post" resetOnSuccess class="flex flex-col gap-4">
                {#snippet children({ errors, processing })}
                    {@render fields(errors, null)}
                    <Button type="submit" class="self-start" disabled={processing}>Add category</Button>
                {/snippet}
            </Form>
        </Card.Content>
    </Card.Root>

    {#if deleteError}<p class="text-sm text-destructive">{deleteError}</p>{/if}

    <Table.Root>
        <Table.Header>
            <Table.Row>
                <Table.Head>Name</Table.Head>
                <Table.Head>Kind</Table.Head>
                <Table.Head></Table.Head>
            </Table.Row>
        </Table.Header>
        <Table.Body>
            {#each categories as category (category.id)}
                <Table.Row>
                    <Table.Cell class="font-medium">
                        <span class="mr-2 inline-block size-3 rounded-full" style:background-color={category.color ?? '#737373'}></span>
                        {category.name}
                    </Table.Cell>
                    <Table.Cell class="capitalize">{category.kind}</Table.Cell>
                    <Table.Cell class="text-right">
                        <Button variant="ghost" size="sm" onclick={() => (editing = category)}>Edit</Button>
                        <Button variant="ghost" size="sm" onclick={() => destroy(category)}>Delete</Button>
                    </Table.Cell>
                </Table.Row>
            {/each}
        </Table.Body>
    </Table.Root>
</AppLayout>

<Dialog.Root open={editing !== null} onOpenChange={(open) => !open && (editing = null)}>
    <Dialog.Content>
        <Dialog.Header><Dialog.Title>Edit category</Dialog.Title></Dialog.Header>
        {#if editing}
            <Form
                action={`/categories/${editing.id}`}
                method="put"
                options={{ preserveScroll: true }}
                onSuccess={() => (editing = null)}
                class="flex flex-col gap-4"
            >
                {#snippet children({ errors, processing })}
                    {@render fields(errors, editing)}
                    <Button type="submit" class="self-start" disabled={processing}>Save</Button>
                {/snippet}
            </Form>
        {/if}
    </Dialog.Content>
</Dialog.Root>
