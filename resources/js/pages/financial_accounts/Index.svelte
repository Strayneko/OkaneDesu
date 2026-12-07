<script lang="ts">
    import { t } from '@/lib/i18n';
    import { Link, router } from '@inertiajs/svelte';
    import Check from '@lucide/svelte/icons/check';
    import Landmark from '@lucide/svelte/icons/landmark';
    import Plus from '@lucide/svelte/icons/plus';
    import Smartphone from '@lucide/svelte/icons/smartphone';
    import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
    import Wallet from '@lucide/svelte/icons/wallet';
    import ConfirmDialog from '@/components/ConfirmDialog.svelte';
    import EmptyState from '@/components/EmptyState.svelte';
    import Money from '@/components/Money.svelte';
    import PageHeader from '@/components/PageHeader.svelte';
    import { Button, buttonVariants } from '@/components/ui/button';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { dateTime, money } from '@/lib/format';
    import type { Account } from '@/types';

    interface Balance {
        id: number;
        calculated: string;
        confirmed_at: string | null;
        /** The bank app's balance minus the calculated one when it was entered; null until it's entered */
        confirmed_difference: string | null;
    }

    interface Props {
        accounts: Account[];
        /** Active accounts only */
        balances: Balance[];
    }

    let { accounts, balances }: Props = $props();

    let archiving = $state<Account | null>(null);

    const active = $derived(accounts.filter((account) => !account.archived_at));
    const archived = $derived(accounts.filter((account) => account.archived_at));
    const balanceById = $derived(new Map(balances.map((balance) => [balance.id, balance])));
    const icons = { bank: Landmark, cash: Wallet, ewallet: Smartphone };
</script>

{#snippet card(account: Account)}
    {@const Icon = icons[account.kind]}
    {@const balance = balanceById.get(account.id)}
    {@const gap = balance?.confirmed_difference != null ? Number(balance.confirmed_difference) : null}
    <article class="relative flex flex-col gap-5 rounded-xl border bg-card p-5 transition-colors hover:border-foreground/20">
        <div class="flex items-start gap-3">
            <div class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-muted text-muted-foreground">
                <Icon class="size-4" />
            </div>
            <div class="flex min-w-0 flex-1 flex-col">
                <!-- The name's link covers the card, so the whole card opens the account's transactions. -->
                <h2 class="truncate text-[15px] font-medium">
                    <Link href={`/transactions?account=${account.id}`} class="outline-none after:absolute after:inset-0 after:rounded-xl focus-visible:after:ring-3 focus-visible:after:ring-ring/50"
                        >{account.name}</Link
                    >
                </h2>
                <p class="truncate text-xs text-muted-foreground">
                    {[t(`enums.account_kind.${account.kind}`), account.bank?.toUpperCase()].filter(Boolean).join(' · ')}{#if account.account_mask}{' · '}<span
                            class="font-mono">{account.account_mask}</span
                        >{/if}
                </p>
            </div>
        </div>

        {#if balance}
            <div class="flex flex-col gap-1.5" data-tour="accounts.balance">
                <Money amount={balance.calculated} currency={account.currency} class="text-2xl font-medium" />
                {#if gap === null}
                    <p class="text-xs text-muted-foreground">{t('accounts.check_missing')}</p>
                {:else if gap === 0}
                    <p class="flex items-center gap-1.5 text-xs text-subtle">
                        <Check class="size-3.5 text-positive" aria-hidden="true" />{t('accounts.check_matches')}
                        {#if balance.confirmed_at}<span class="text-muted-foreground">· {dateTime(balance.confirmed_at)}</span>{/if}
                    </p>
                {:else}
                    <p class="flex items-center gap-1.5 text-xs text-warning">
                        <TriangleAlert class="size-3.5" aria-hidden="true" />{t(gap > 0 ? 'accounts.check_more' : 'accounts.check_less', {
                            amount: money(Math.abs(gap), account.currency),
                        })}
                        {#if balance.confirmed_at}<span class="text-muted-foreground">· {dateTime(balance.confirmed_at)}</span>{/if}
                    </p>
                {/if}
            </div>
        {/if}

        <div class="relative -mx-2 -mb-2 flex gap-1 border-t pt-3">
            <Link href={`/financial-accounts/${account.id}/edit`} class={buttonVariants({ variant: 'ghost', size: 'sm' })}>{t('common.edit')}</Link>
            {#if !account.archived_at}
                <Button variant="ghost" size="sm" class="text-subtle" onclick={() => (archiving = account)} data-tour="accounts.archive">{t('accounts.archive')}</Button>
            {/if}
        </div>
    </article>
{/snippet}

<AppLayout>
    <PageHeader guide="accounts" title={t('accounts.title')} description={t('accounts.description')}>
        {#snippet actions()}
            <Link href="/financial-accounts/create" class={buttonVariants()} data-tour="accounts.add"><Plus />{t('accounts.new')}</Link>
        {/snippet}
    </PageHeader>

    {#if active.length}
        <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
            {#each active as account (account.id)}
                {@render card(account)}
            {/each}
        </div>
    {:else}
        <div class="rounded-xl border bg-card">
            <EmptyState icon={Landmark} title={t('accounts.empty_title')}>
                {t('accounts.empty_body')}
                {#snippet action()}
                    <Link href="/financial-accounts/create" class={buttonVariants({ variant: 'outline', size: 'sm' })}>{t('common.add_account')}</Link>
                {/snippet}
            </EmptyState>
        </div>
    {/if}

    {#if archived.length}
        <section class="flex flex-col gap-4">
            <div class="flex flex-col gap-0.5">
                <h2 class="text-[15px] font-medium">{t('accounts.archived_title')}</h2>
                <p class="text-xs text-muted-foreground">{t('accounts.archived_description')}</p>
            </div>
            <div class="grid gap-4 opacity-70 sm:grid-cols-2 xl:grid-cols-3">
                {#each archived as account (account.id)}
                    {@render card(account)}
                {/each}
            </div>
        </section>
    {/if}
</AppLayout>

<ConfirmDialog
    open={archiving !== null}
    title={t('accounts.archive_title', { name: archiving?.name ?? '' })}
    description={t('accounts.archive_body')}
    confirmLabel={t('accounts.archive_confirm')}
    onConfirm={() => {
        if (archiving) router.delete(`/financial-accounts/${archiving.id}`, { onFinish: () => (archiving = null) });
    }}
    onCancel={() => (archiving = null)}
/>
