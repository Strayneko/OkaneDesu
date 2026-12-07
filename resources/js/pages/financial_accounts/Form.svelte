<script lang="ts">
    import { t } from '@/lib/i18n';
    import { Form, Link } from '@inertiajs/svelte';
    import ArrowLeft from '@lucide/svelte/icons/arrow-left';
    import Field from '@/components/Field.svelte';
    import PageHeader from '@/components/PageHeader.svelte';
    import { Button, buttonVariants } from '@/components/ui/button';
    import { Input } from '@/components/ui/input';
    import SelectInput from '@/components/SelectInput.svelte';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import type { Account, AccountKind, Bank } from '@/types';

    interface Props {
        account: Account | null;
        banks: Bank[];
    }

    let { account, banks }: Props = $props();

    const kinds: AccountKind[] = ['bank', 'cash', 'ewallet'];
</script>

<AppLayout>
    <PageHeader guide="account_form"
        title={account ? t('account_form.edit_title', { name: account.name }) : t('account_form.new_title')}
        description={t('account_form.description')}
    >
        {#snippet back()}
            <Link href="/financial-accounts" class="inline-flex items-center gap-1.5 text-sm text-subtle transition-colors duration-150 hover:text-foreground">
                <ArrowLeft class="size-4" />{t('account_form.back')}
            </Link>
        {/snippet}
    </PageHeader>

    <Form
        action={account ? `/financial-accounts/${account.id}` : '/financial-accounts'}
        method={account ? 'put' : 'post'}
        class="flex max-w-2xl flex-col gap-8 rounded-xl border bg-card p-5 sm:p-6"
    >
        {#snippet children({ errors, processing })}
            <fieldset class="flex flex-col gap-4" data-tour="account_form.name">
                <legend class="mb-4 text-[15px] font-medium">{t('account_form.account_legend')}</legend>
                <div class="grid gap-4 sm:grid-cols-2">
                    <Field id="name" label={t('common.name')} required hint={t('account_form.name_hint')} error={errors.name}>
                        <Input id="name" name="name" value={account?.name ?? ''} required />
                    </Field>
                    <Field id="kind" label={t('account_form.kind')} required error={errors.kind}>
                        <SelectInput
                            id="kind"
                            name="kind"
                            value={account?.kind ?? 'bank'}
                            items={kinds.map((kind) => ({ value: kind, label: t(`enums.account_kind.${kind}`) }))}
                            class="w-full"
                        />
                    </Field>
                </div>
            </fieldset>

            <fieldset class="flex flex-col gap-4" data-tour="account_form.matching">
                <legend class="mb-1 text-[15px] font-medium">{t('account_form.matching_legend')}</legend>
                <p class="mb-3 text-sm text-subtle">{t('account_form.matching_body')}</p>
                <div class="grid gap-4 sm:grid-cols-2">
                    <Field id="bank" label={t('common.bank')} error={errors.bank}>
                        <SelectInput
                            id="bank"
                            name="bank"
                            value={account?.bank ?? ''}
                            items={[{ value: '', label: t('account_form.no_bank') }, ...banks.map((bank) => ({ value: bank.key, label: bank.name }))]}
                            class="w-full"
                        />
                    </Field>
                    <Field id="account_mask" label={t('account_form.mask')} error={errors.account_mask}>
                        <Input id="account_mask" name="account_mask" value={account?.account_mask ?? ''} placeholder="9392xxxx34" class="font-mono" />
                    </Field>
                </div>
            </fieldset>

            <fieldset class="flex flex-col gap-4" data-tour="account_form.balances">
                <legend class="mb-4 text-[15px] font-medium">{t('account_form.balances_legend')}</legend>
                <div class="grid gap-4 sm:grid-cols-3">
                    <Field id="currency" label={t('account_form.currency')} required error={errors.currency}>
                        <Input id="currency" name="currency" value={account?.currency ?? 'IDR'} maxlength={3} class="font-mono uppercase" required />
                    </Field>
                    <Field id="opening_balance" label={t('account_form.opening_balance')} required hint={t('account_form.opening_balance_hint')} error={errors.opening_balance}>
                        <Input id="opening_balance" name="opening_balance" type="number" step="0.01" inputmode="decimal" value={account?.opening_balance ?? '0'} class="font-mono tabular-nums" required />
                    </Field>
                    <Field id="confirmed_balance" label={t('account_form.confirmed_balance')} hint={t('account_form.confirmed_balance_hint')} error={errors.confirmed_balance}>
                        <Input id="confirmed_balance" name="confirmed_balance" type="number" step="0.01" inputmode="decimal" value={account?.confirmed_balance ?? ''} class="font-mono tabular-nums" />
                    </Field>
                </div>
            </fieldset>

            <div class="flex items-center gap-2 border-t pt-6">
                <Button type="submit" disabled={processing}>{account ? t('common.save_changes') : t('common.add_account')}</Button>
                <Link href="/financial-accounts" class={buttonVariants({ variant: 'ghost' })}>{t('common.cancel')}</Link>
            </div>
        {/snippet}
    </Form>
</AppLayout>
