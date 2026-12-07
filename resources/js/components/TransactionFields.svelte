<script lang="ts">
    import { t } from '@/lib/i18n';
    import DateTimePicker from '@/components/DateTimePicker.svelte';
    import Field from '@/components/Field.svelte';
    import Money from '@/components/Money.svelte';
    import { Input } from '@/components/ui/input';
    import * as NativeSelect from '@/components/ui/native-select';
    import { Textarea } from '@/components/ui/textarea';
    import { toLocalInput } from '@/lib/format';
    import type { Account, Category, Transaction, TransactionType } from '@/types';

    interface Props {
        errors: Record<string, string>;
        accounts: Account[];
        categories: Category[];
        /** Starting values: the transaction being edited, or a prefill */
        values?: Partial<Transaction>;
        /** Fill a missing type, account and date with defaults; off leaves them empty for the person to choose */
        guess?: boolean;
    }

    let { errors, accounts, categories, values = {}, guess = true }: Props = $props();

    // svelte-ignore state_referenced_locally
    let kind = $state<TransactionType | undefined>(values.kind ?? (guess ? 'expense' : undefined));

    const selectableAccounts = $derived(
        accounts.filter(
            (account) => !account.archived_at || account.id === values.financial_account_id || account.id === values.transfer_account_id,
        ),
    );
    const kinds: { value: TransactionType; label: string }[] = [
        { value: 'expense', label: t('transaction_fields.kinds.expense') },
        { value: 'income', label: t('transaction_fields.kinds.income') },
        { value: 'transfer', label: t('transaction_fields.kinds.transfer') },
    ];
</script>

    <fieldset class="flex flex-col gap-4">
        <legend class="mb-4 text-[15px] font-medium">{t('transaction_fields.amount_legend')}</legend>
        <div class="grid gap-1.5">
            <span id="kind-label" class="text-sm font-medium">{t('transaction_fields.type')}<span class="ml-0.5 text-muted-foreground" aria-hidden="true">*</span></span>
            <div role="radiogroup" aria-labelledby="kind-label" class="grid grid-cols-3 gap-1 rounded-lg bg-muted p-1">
                {#each kinds as option (option.value)}
                    <label
                        class="flex h-8 cursor-pointer items-center justify-center rounded-md text-sm text-subtle transition-colors duration-150 has-checked:bg-card has-checked:font-medium has-checked:text-foreground has-checked:shadow-xs has-focus-visible:ring-2 has-focus-visible:ring-ring"
                    >
                        <input type="radio" name="kind" value={option.value} bind:group={kind} class="sr-only" required />
                        {option.label}
                    </label>
                {/each}
            </div>
            {#if errors.kind}<p class="text-xs text-negative">{errors.kind}</p>{/if}
        </div>
        <div class="grid gap-4 sm:grid-cols-2">
            <Field id="amount" label={t('transaction_fields.amount')} required error={errors.amount}>
                <Input
                    id="amount"
                    name="amount"
                    type="number"
                    step="0.01"
                    min="0.01"
                    inputmode="decimal"
                    value={values.amount ?? ''}
                    class="font-mono tabular-nums"
                    required
                />
            </Field>
            <Field id="fee" label={t('transaction_fields.fee')} hint={t('transaction_fields.fee_hint')} error={errors.fee}>
                <Input id="fee" name="fee" type="number" step="0.01" min="0" inputmode="decimal" value={values.fee ?? ''} class="font-mono tabular-nums" />
            </Field>
        </div>
    </fieldset>

    <fieldset class="flex flex-col gap-4">
        <legend class="mb-4 text-[15px] font-medium">{t('transaction_fields.details_legend')}</legend>
        <Field id="description" label={t('transaction_fields.description')} required error={errors.description}>
            <Textarea id="description" name="description" rows={2} value={values.description ?? ''} required />
        </Field>
        <div class="grid gap-4 sm:grid-cols-2">
            <Field id="counterparty" label={t('transaction_fields.counterparty')} hint={t('transaction_fields.counterparty_hint')} error={errors.counterparty}>
                <Input id="counterparty" name="counterparty" value={values.counterparty ?? ''} />
            </Field>
            <Field id="category_id" label={t('common.category')} error={errors.category_id}>
                <NativeSelect.Root id="category_id" name="category_id" value={String(values.category_id ?? '')} class="w-full">
                    <NativeSelect.Option value="">{t('transaction_fields.let_rules_decide')}</NativeSelect.Option>
                    {#each categories as category (category.id)}
                        <NativeSelect.Option value={String(category.id)}>{category.name}</NativeSelect.Option>
                    {/each}
                </NativeSelect.Root>
            </Field>
        </div>
    </fieldset>

    <fieldset class="flex flex-col gap-4">
        <legend class="mb-4 text-[15px] font-medium">{t('transaction_fields.when_legend')}</legend>
        <div class="grid gap-4 sm:grid-cols-2">
            <Field id="financial_account_id" label={t('common.account')} required error={errors.financial_account_id}>
                <NativeSelect.Root
                    id="financial_account_id"
                    name="financial_account_id"
                    value={String(values.financial_account_id ?? (guess ? selectableAccounts[0]?.id : undefined) ?? '')}
                    class="w-full"
                    required
                >
                    {#if !guess && !values.financial_account_id}
                        <NativeSelect.Option value="" disabled>{t('transaction_fields.choose_account')}</NativeSelect.Option>
                    {/if}
                    {#each selectableAccounts as account (account.id)}
                        <NativeSelect.Option value={String(account.id)}>{account.name}</NativeSelect.Option>
                    {/each}
                </NativeSelect.Root>
            </Field>
            {#if kind === 'transfer'}
                <Field id="transfer_account_id" label={t('transaction_fields.transfer_account')} hint={t('transaction_fields.transfer_account_hint')} error={errors.transfer_account_id}>
                    <NativeSelect.Root id="transfer_account_id" name="transfer_account_id" value={String(values.transfer_account_id ?? '')} class="w-full">
                        <NativeSelect.Option value="">{t('transaction_fields.not_my_account')}</NativeSelect.Option>
                        {#each selectableAccounts as account (account.id)}
                            <NativeSelect.Option value={String(account.id)}>{account.name}</NativeSelect.Option>
                        {/each}
                    </NativeSelect.Root>
                    {#if values.transfer_amount && values.transfer_account_id}
                        <p class="text-xs text-muted-foreground">
                            {t('transaction_fields.arrived_as')}
                            <Money amount={values.transfer_amount} currency={accounts.find((account) => account.id === values.transfer_account_id)?.currency} />
                        </p>
                    {/if}
                </Field>
            {/if}
            <Field id="occurred_at" label={t('transaction_fields.occurred_at')} required hint={t('transaction_fields.occurred_at_hint')} error={errors.occurred_at}>
                <DateTimePicker
                    id="occurred_at"
                    name="occurred_at"
                    value={values.occurred_at || guess ? toLocalInput(values.occurred_at ?? new Date()) : ''}
                    invalid={Boolean(errors.occurred_at)}
                />
            </Field>
            <Field id="status" label={t('common.status')} required hint={t('transaction_fields.status_hint')} error={errors.status}>
                <NativeSelect.Root id="status" name="status" value={values.status ?? 'confirmed'} class="w-full">
                    <NativeSelect.Option value="confirmed">{t('enums.transaction_status.confirmed')}</NativeSelect.Option>
                    <NativeSelect.Option value="pending">{t('enums.transaction_status.pending')}</NativeSelect.Option>
                    <NativeSelect.Option value="reversed">{t('enums.transaction_status.reversed')}</NativeSelect.Option>
                    <NativeSelect.Option value="refunded">{t('enums.transaction_status.refunded')}</NativeSelect.Option>
                </NativeSelect.Root>
            </Field>
        </div>
    </fieldset>
