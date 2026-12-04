<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';
    import ArrowLeft from '@lucide/svelte/icons/arrow-left';
    import Field from '@/components/Field.svelte';
    import PageHeader from '@/components/PageHeader.svelte';
    import { Button, buttonVariants } from '@/components/ui/button';
    import { Input } from '@/components/ui/input';
    import * as NativeSelect from '@/components/ui/native-select';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import type { Account, Bank } from '@/types';

    interface Props {
        account: Account | null;
        banks: Bank[];
    }

    let { account, banks }: Props = $props();
</script>

<AppLayout>
    <PageHeader
        title={account ? `Edit ${account.name}` : 'New account'}
        description="Where your money sits. Add the bank and masked account number so bank emails find it."
    >
        {#snippet back()}
            <Link href="/financial-accounts" class="inline-flex items-center gap-1.5 text-sm text-subtle transition-colors duration-150 hover:text-foreground">
                <ArrowLeft class="size-4" />Accounts
            </Link>
        {/snippet}
    </PageHeader>

    <Form
        action={account ? `/financial-accounts/${account.id}` : '/financial-accounts'}
        method={account ? 'put' : 'post'}
        class="flex max-w-2xl flex-col gap-8 rounded-xl border bg-card p-5 sm:p-6"
    >
        {#snippet children({ errors, processing })}
            <fieldset class="flex flex-col gap-4">
                <legend class="mb-4 text-[15px] font-medium">Account</legend>
                <div class="grid gap-4 sm:grid-cols-2">
                    <Field id="name" label="Name" hint="For example: BCA Tahapan" error={errors.name}>
                        <Input id="name" name="name" value={account?.name ?? ''} required />
                    </Field>
                    <Field id="kind" label="Kind" error={errors.kind}>
                        <NativeSelect.Root id="kind" name="kind" value={account?.kind ?? 'bank'} class="w-full">
                            <NativeSelect.Option value="bank">Bank</NativeSelect.Option>
                            <NativeSelect.Option value="cash">Cash</NativeSelect.Option>
                            <NativeSelect.Option value="ewallet">E-wallet</NativeSelect.Option>
                        </NativeSelect.Root>
                    </Field>
                </div>
            </fieldset>

            <fieldset class="flex flex-col gap-4">
                <legend class="mb-1 text-[15px] font-medium">Email matching</legend>
                <p class="mb-3 text-sm text-subtle">Bank emails show a masked account number. Enter it exactly as the email does.</p>
                <div class="grid gap-4 sm:grid-cols-2">
                    <Field id="bank" label="Bank" error={errors.bank}>
                        <NativeSelect.Root id="bank" name="bank" value={account?.bank ?? ''} class="w-full">
                            <NativeSelect.Option value="">None</NativeSelect.Option>
                            {#each banks as bank (bank.key)}
                                <NativeSelect.Option value={bank.key}>{bank.name}</NativeSelect.Option>
                            {/each}
                        </NativeSelect.Root>
                    </Field>
                    <Field id="account_mask" label="Masked account number" error={errors.account_mask}>
                        <Input id="account_mask" name="account_mask" value={account?.account_mask ?? ''} placeholder="9392xxxx34" class="font-mono" />
                    </Field>
                </div>
            </fieldset>

            <fieldset class="flex flex-col gap-4">
                <legend class="mb-4 text-[15px] font-medium">Balances</legend>
                <div class="grid gap-4 sm:grid-cols-3">
                    <Field id="currency" label="Currency" error={errors.currency}>
                        <Input id="currency" name="currency" value={account?.currency ?? 'IDR'} maxlength={3} class="font-mono uppercase" required />
                    </Field>
                    <Field id="opening_balance" label="Opening balance" hint="Before your first transaction" error={errors.opening_balance}>
                        <Input id="opening_balance" name="opening_balance" type="number" step="0.01" inputmode="decimal" value={account?.opening_balance ?? '0'} class="font-mono tabular-nums" required />
                    </Field>
                    <Field id="confirmed_balance" label="Balance in the bank app" hint="Today's balance, to check against" error={errors.confirmed_balance}>
                        <Input id="confirmed_balance" name="confirmed_balance" type="number" step="0.01" inputmode="decimal" value={account?.confirmed_balance ?? ''} class="font-mono tabular-nums" />
                    </Field>
                </div>
            </fieldset>

            <div class="flex items-center gap-2 border-t pt-6">
                <Button type="submit" disabled={processing}>{account ? 'Save changes' : 'Add account'}</Button>
                <Link href="/financial-accounts" class={buttonVariants({ variant: 'ghost' })}>Cancel</Link>
            </div>
        {/snippet}
    </Form>
</AppLayout>
