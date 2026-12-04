<script lang="ts">
    import { Form, Link, router } from '@inertiajs/svelte';
    import Field from '@/components/Field.svelte';
    import { Badge } from '@/components/ui/badge';
    import { Button, buttonVariants } from '@/components/ui/button';
    import * as Card from '@/components/ui/card';
    import { Input } from '@/components/ui/input';
    import * as NativeSelect from '@/components/ui/native-select';
    import { Textarea } from '@/components/ui/textarea';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { dateTime, toLocalInput } from '@/lib/format';
    import type { Account, Audit, Category, Transaction } from '@/types';

    interface Props {
        transaction: Transaction | null;
        audits: Audit[];
        accounts: Account[];
        categories: Category[];
    }

    let { transaction, audits, accounts, categories }: Props = $props();

    const selectableAccounts = $derived(
        accounts.filter((account) => !account.archived_at || account.id === transaction?.financial_account_id),
    );

    function destroy() {
        if (transaction && confirm('Delete this transaction?')) {
            router.delete(`/transactions/${transaction.id}`);
        }
    }
</script>

<AppLayout title={transaction ? 'Edit transaction' : 'New transaction'}>
    <Card.Root class="max-w-2xl">
        <Card.Content>
            <Form
                action={transaction ? `/transactions/${transaction.id}` : '/transactions'}
                method={transaction ? 'put' : 'post'}
                class="flex flex-col gap-4"
            >
                {#snippet children({ errors, processing })}
                    <div class="grid gap-4 sm:grid-cols-2">
                        <Field id="financial_account_id" label="Account" error={errors.financial_account_id}>
                            <NativeSelect.Root
                                id="financial_account_id"
                                name="financial_account_id"
                                value={String(transaction?.financial_account_id ?? selectableAccounts[0]?.id ?? '')}
                                class="w-full"
                            >
                                {#each selectableAccounts as account (account.id)}
                                    <NativeSelect.Option value={String(account.id)}>{account.name}</NativeSelect.Option>
                                {/each}
                            </NativeSelect.Root>
                        </Field>
                        <Field id="kind" label="Type" error={errors.kind}>
                            <NativeSelect.Root id="kind" name="kind" value={transaction?.kind ?? 'expense'} class="w-full">
                                <NativeSelect.Option value="expense">Expense</NativeSelect.Option>
                                <NativeSelect.Option value="income">Income</NativeSelect.Option>
                                <NativeSelect.Option value="transfer">Transfer</NativeSelect.Option>
                            </NativeSelect.Root>
                        </Field>
                        <Field id="amount" label="Amount" error={errors.amount}>
                            <Input id="amount" name="amount" type="number" step="0.01" min="0.01" value={transaction?.amount ?? ''} required />
                        </Field>
                        <Field id="fee" label="Fee" error={errors.fee}>
                            <Input id="fee" name="fee" type="number" step="0.01" min="0" value={transaction?.fee ?? ''} />
                        </Field>
                        <Field id="occurred_at" label="Date & time (WIB)" error={errors.occurred_at}>
                            <Input
                                id="occurred_at"
                                name="occurred_at"
                                type="datetime-local"
                                value={toLocalInput(transaction?.occurred_at ?? new Date())}
                                required
                            />
                        </Field>
                        <Field id="status" label="Status" error={errors.status}>
                            <NativeSelect.Root id="status" name="status" value={transaction?.status ?? 'confirmed'} class="w-full">
                                <NativeSelect.Option value="confirmed">Confirmed</NativeSelect.Option>
                                <NativeSelect.Option value="pending">Pending</NativeSelect.Option>
                                <NativeSelect.Option value="reversed">Reversed</NativeSelect.Option>
                                <NativeSelect.Option value="refunded">Refunded</NativeSelect.Option>
                            </NativeSelect.Root>
                        </Field>
                    </div>
                    <Field id="description" label="Description" error={errors.description}>
                        <Textarea id="description" name="description" value={transaction?.description ?? ''} required />
                    </Field>
                    <div class="grid gap-4 sm:grid-cols-2">
                        <Field id="counterparty" label="Counterparty" error={errors.counterparty}>
                            <Input id="counterparty" name="counterparty" value={transaction?.counterparty ?? ''} />
                        </Field>
                        <Field id="category_id" label="Category" error={errors.category_id}>
                            <NativeSelect.Root id="category_id" name="category_id" value={String(transaction?.category_id ?? '')} class="w-full">
                                <NativeSelect.Option value="">Let rules decide</NativeSelect.Option>
                                {#each categories as category (category.id)}
                                    <NativeSelect.Option value={String(category.id)}>{category.name}</NativeSelect.Option>
                                {/each}
                            </NativeSelect.Root>
                        </Field>
                    </div>
                    <div class="flex gap-2">
                        <Button type="submit" disabled={processing}>Save</Button>
                        <Link href="/transactions" class={buttonVariants({ variant: 'ghost' })}>Cancel</Link>
                        {#if transaction}
                            <Button type="button" variant="destructive" class="ml-auto" onclick={destroy}>Delete</Button>
                        {/if}
                    </div>
                {/snippet}
            </Form>
        </Card.Content>
    </Card.Root>

    {#if audits.length}
        <Card.Root class="max-w-2xl">
            <Card.Header><Card.Title>History</Card.Title></Card.Header>
            <Card.Content class="flex flex-col gap-3 text-sm">
                {#each audits as audit (audit.id)}
                    <div>
                        <Badge variant="outline">{audit.action}</Badge>
                        <span class="text-muted-foreground">{dateTime(audit.created_at)}</span>
                        {#if audit.action === 'updated'}
                            <ul class="mt-1 list-inside list-disc text-muted-foreground">
                                {#each Object.entries(audit.changes as Record<string, { from: unknown; to: unknown }>) as [column, change] (column)}
                                    <li>{column}: {String(change.from ?? '—')} → {String(change.to ?? '—')}</li>
                                {/each}
                            </ul>
                        {/if}
                    </div>
                {/each}
            </Card.Content>
        </Card.Root>
    {/if}
</AppLayout>
