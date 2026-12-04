<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';
    import Field from '@/components/Field.svelte';
    import { Button, buttonVariants } from '@/components/ui/button';
    import * as Card from '@/components/ui/card';
    import { Input } from '@/components/ui/input';
    import * as NativeSelect from '@/components/ui/native-select';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import type { Account } from '@/types';

    interface Props {
        account: Account | null;
    }

    let { account }: Props = $props();
</script>

<AppLayout title={account ? 'Edit account' : 'New account'}>
    <Card.Root class="max-w-xl">
        <Card.Content>
            <Form
                action={account ? `/financial-accounts/${account.id}` : '/financial-accounts'}
                method={account ? 'put' : 'post'}
                class="flex flex-col gap-4"
            >
                {#snippet children({ errors, processing })}
                    <Field id="name" label="Name" error={errors.name}>
                        <Input id="name" name="name" value={account?.name ?? ''} required />
                    </Field>
                    <Field id="kind" label="Kind" error={errors.kind}>
                        <NativeSelect.Root id="kind" name="kind" value={account?.kind ?? 'bank'} class="w-full">
                            <NativeSelect.Option value="bank">Bank</NativeSelect.Option>
                            <NativeSelect.Option value="cash">Cash</NativeSelect.Option>
                            <NativeSelect.Option value="ewallet">E-wallet</NativeSelect.Option>
                        </NativeSelect.Root>
                    </Field>
                    <div class="grid gap-4 sm:grid-cols-2">
                        <Field id="bank" label="Bank (e.g. bca)" error={errors.bank}>
                            <Input id="bank" name="bank" value={account?.bank ?? ''} />
                        </Field>
                        <Field id="account_mask" label="Account number (masked)" error={errors.account_mask}>
                            <Input id="account_mask" name="account_mask" value={account?.account_mask ?? ''} placeholder="9392xxxx34" />
                        </Field>
                    </div>
                    <div class="grid gap-4 sm:grid-cols-3">
                        <Field id="currency" label="Currency" error={errors.currency}>
                            <Input id="currency" name="currency" value={account?.currency ?? 'IDR'} maxlength={3} required />
                        </Field>
                        <Field id="opening_balance" label="Opening balance" error={errors.opening_balance}>
                            <Input id="opening_balance" name="opening_balance" type="number" step="0.01" value={account?.opening_balance ?? '0'} required />
                        </Field>
                        <Field id="confirmed_balance" label="Confirmed balance" error={errors.confirmed_balance}>
                            <Input id="confirmed_balance" name="confirmed_balance" type="number" step="0.01" value={account?.confirmed_balance ?? ''} />
                        </Field>
                    </div>
                    <div class="flex gap-2">
                        <Button type="submit" disabled={processing}>Save</Button>
                        <Link href="/financial-accounts" class={buttonVariants({ variant: 'ghost' })}>Cancel</Link>
                    </div>
                {/snippet}
            </Form>
        </Card.Content>
    </Card.Root>
</AppLayout>
