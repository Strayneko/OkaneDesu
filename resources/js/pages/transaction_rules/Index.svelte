<script lang="ts">
    import { Form, router } from '@inertiajs/svelte';
    import Field from '@/components/Field.svelte';
    import { Badge } from '@/components/ui/badge';
    import { Button } from '@/components/ui/button';
    import * as Card from '@/components/ui/card';
    import { Checkbox } from '@/components/ui/checkbox';
    import * as Dialog from '@/components/ui/dialog';
    import { Input } from '@/components/ui/input';
    import { Label } from '@/components/ui/label';
    import * as NativeSelect from '@/components/ui/native-select';
    import * as Table from '@/components/ui/table';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import type { Category, Rule } from '@/types';

    interface Props {
        rules: Rule[];
        categories: Category[];
    }

    let { rules, categories }: Props = $props();

    let editing = $state<Rule | null>(null);
    const categoryName = $derived(new Map(categories.map((category) => [category.id, category.name])));

    function destroy(rule: Rule) {
        if (confirm('Delete this rule?')) {
            router.delete(`/transaction-rules/${rule.id}`, { preserveScroll: true });
        }
    }
</script>

{#snippet fields(errors: Record<string, string>, rule: Rule | null)}
    <div class="grid gap-4 sm:grid-cols-3">
        <Field id="field" label="When" error={errors.field}>
            <NativeSelect.Root id="field" name="field" value={rule?.field ?? 'counterparty'} class="w-full">
                <NativeSelect.Option value="counterparty">Counterparty</NativeSelect.Option>
                <NativeSelect.Option value="description">Description</NativeSelect.Option>
                <NativeSelect.Option value="sender">Email sender</NativeSelect.Option>
            </NativeSelect.Root>
        </Field>
        <Field id="operator" label="Operator" error={errors.operator}>
            <NativeSelect.Root id="operator" name="operator" value={rule?.operator ?? 'contains'} class="w-full">
                <NativeSelect.Option value="contains">contains</NativeSelect.Option>
                <NativeSelect.Option value="equals">equals</NativeSelect.Option>
                <NativeSelect.Option value="starts_with">starts with</NativeSelect.Option>
            </NativeSelect.Root>
        </Field>
        <Field id="value" label="Text" error={errors.value}>
            <Input id="value" name="value" value={rule?.value ?? ''} required />
        </Field>
        <Field id="category_id" label="Set category" error={errors.category_id}>
            <NativeSelect.Root id="category_id" name="category_id" value={String(rule?.category_id ?? categories[0]?.id ?? '')} class="w-full">
                {#each categories as category (category.id)}
                    <NativeSelect.Option value={String(category.id)}>{category.name}</NativeSelect.Option>
                {/each}
            </NativeSelect.Root>
        </Field>
        <Field id="transaction_type" label="Only for" error={errors.transaction_type}>
            <NativeSelect.Root id="transaction_type" name="transaction_type" value={rule?.transaction_type ?? ''} class="w-full">
                <NativeSelect.Option value="">Any type</NativeSelect.Option>
                <NativeSelect.Option value="expense">Expense</NativeSelect.Option>
                <NativeSelect.Option value="income">Income</NativeSelect.Option>
                <NativeSelect.Option value="transfer">Transfer</NativeSelect.Option>
            </NativeSelect.Root>
        </Field>
        <Field id="priority" label="Priority (lower runs first)" error={errors.priority}>
            <Input id="priority" name="priority" type="number" min="0" value={rule?.priority ?? 100} required />
        </Field>
    </div>
    <div class="flex items-center gap-2">
        <Checkbox id="active" name="active" value="1" checked={rule?.active ?? true} />
        <Label for="active">Active</Label>
    </div>
{/snippet}

<AppLayout title="Rules">
    <Card.Root>
        <Card.Content>
            <Form action="/transaction-rules" method="post" resetOnSuccess class="flex flex-col gap-4">
                {#snippet children({ errors, processing })}
                    {@render fields(errors, null)}
                    <Button type="submit" class="self-start" disabled={processing}>Add rule</Button>
                {/snippet}
            </Form>
        </Card.Content>
    </Card.Root>

    <Table.Root>
        <Table.Header>
            <Table.Row>
                <Table.Head>Priority</Table.Head>
                <Table.Head>Condition</Table.Head>
                <Table.Head>Category</Table.Head>
                <Table.Head></Table.Head>
            </Table.Row>
        </Table.Header>
        <Table.Body>
            {#each rules as rule (rule.id)}
                <Table.Row class={rule.active ? '' : 'opacity-60'}>
                    <Table.Cell>{rule.priority}</Table.Cell>
                    <Table.Cell>
                        {rule.field} {rule.operator.replace('_', ' ')} “{rule.value}”
                        {#if rule.transaction_type}<Badge variant="outline">{rule.transaction_type}</Badge>{/if}
                        {#if !rule.active}<Badge variant="secondary">Inactive</Badge>{/if}
                    </Table.Cell>
                    <Table.Cell>{categoryName.get(rule.category_id)}</Table.Cell>
                    <Table.Cell class="text-right">
                        <Button variant="ghost" size="sm" onclick={() => (editing = rule)}>Edit</Button>
                        <Button variant="ghost" size="sm" onclick={() => destroy(rule)}>Delete</Button>
                    </Table.Cell>
                </Table.Row>
            {:else}
                <Table.Row>
                    <Table.Cell colspan={4} class="text-center text-muted-foreground">
                        No rules yet. The first matching rule (lowest priority) sets a transaction's category.
                    </Table.Cell>
                </Table.Row>
            {/each}
        </Table.Body>
    </Table.Root>
</AppLayout>

<Dialog.Root open={editing !== null} onOpenChange={(open) => !open && (editing = null)}>
    <Dialog.Content class="sm:max-w-2xl">
        <Dialog.Header><Dialog.Title>Edit rule</Dialog.Title></Dialog.Header>
        {#if editing}
            <Form
                action={`/transaction-rules/${editing.id}`}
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
