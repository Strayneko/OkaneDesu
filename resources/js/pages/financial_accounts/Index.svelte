<script lang="ts">
    import { Link, router } from '@inertiajs/svelte';
    import Landmark from '@lucide/svelte/icons/landmark';
    import Plus from '@lucide/svelte/icons/plus';
    import Smartphone from '@lucide/svelte/icons/smartphone';
    import Wallet from '@lucide/svelte/icons/wallet';
    import ConfirmDialog from '@/components/ConfirmDialog.svelte';
    import EmptyState from '@/components/EmptyState.svelte';
    import Money from '@/components/Money.svelte';
    import PageHeader from '@/components/PageHeader.svelte';
    import { Button, buttonVariants } from '@/components/ui/button';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { dateTime } from '@/lib/format';
    import type { Account } from '@/types';

    interface Props {
        accounts: Account[];
    }

    let { accounts }: Props = $props();

    let archiving = $state<Account | null>(null);

    const active = $derived(accounts.filter((account) => !account.archived_at));
    const archived = $derived(accounts.filter((account) => account.archived_at));
    const kinds = {
        bank: { label: 'Bank', icon: Landmark },
        cash: { label: 'Cash', icon: Wallet },
        ewallet: { label: 'E-wallet', icon: Smartphone },
    };
</script>

{#snippet card(account: Account)}
    {@const kind = kinds[account.kind]}
    <article class="flex flex-col gap-5 rounded-xl border bg-card p-5">
        <div class="flex items-start gap-3">
            <div class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-muted text-muted-foreground">
                <kind.icon class="size-4" />
            </div>
            <div class="flex min-w-0 flex-1 flex-col">
                <h2 class="truncate text-[15px] font-medium">{account.name}</h2>
                <p class="truncate text-xs text-muted-foreground">
                    {[kind.label, account.bank?.toUpperCase()].filter(Boolean).join(' · ')}{#if account.account_mask}{' · '}<span
                            class="font-mono">{account.account_mask}</span
                        >{/if}
                </p>
            </div>
        </div>

        <dl class="grid grid-cols-2 gap-4">
            <div class="flex flex-col gap-1">
                <dt class="text-xs text-muted-foreground">Bank showed</dt>
                <dd>
                    {#if account.confirmed_balance !== null}
                        <Money amount={account.confirmed_balance} currency={account.currency} class="text-[15px] font-medium" />
                        {#if account.confirmed_balance_at}
                            <span class="block text-xs text-muted-foreground">{dateTime(account.confirmed_balance_at)}</span>
                        {/if}
                    {:else}
                        <span class="text-sm text-muted-foreground">Not confirmed yet</span>
                    {/if}
                </dd>
            </div>
            <div class="flex flex-col gap-1">
                <dt class="text-xs text-muted-foreground">Opening balance</dt>
                <dd><Money amount={account.opening_balance} currency={account.currency} class="text-sm text-subtle" /></dd>
            </div>
        </dl>

        <div class="-mx-2 -mb-2 flex gap-1 border-t pt-3">
            <Link href={`/financial-accounts/${account.id}/edit`} class={buttonVariants({ variant: 'ghost', size: 'sm' })}>Edit</Link>
            {#if !account.archived_at}
                <Button variant="ghost" size="sm" class="text-subtle" onclick={() => (archiving = account)}>Archive</Button>
            {/if}
        </div>
    </article>
{/snippet}

<AppLayout>
    <PageHeader title="Accounts" description="Bank accounts, cash and e-wallets. Imported emails are matched to an account by its masked number.">
        {#snippet actions()}
            <Link href="/financial-accounts/create" class={buttonVariants()}><Plus />New account</Link>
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
            <EmptyState icon={Landmark} title="No accounts yet">
                Add your bank account with its masked number so imported emails land in the right place.
                {#snippet action()}
                    <Link href="/financial-accounts/create" class={buttonVariants({ variant: 'outline', size: 'sm' })}>Add account</Link>
                {/snippet}
            </EmptyState>
        </div>
    {/if}

    {#if archived.length}
        <section class="flex flex-col gap-4">
            <div class="flex flex-col gap-0.5">
                <h2 class="text-[15px] font-medium">Archived</h2>
                <p class="text-xs text-muted-foreground">Hidden from new transactions. Their history is kept.</p>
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
    title="Archive {archiving?.name}?"
    description="It disappears from the account pickers. Its transactions stay in your history and totals."
    confirmLabel="Archive account"
    onConfirm={() => {
        if (archiving) router.delete(`/financial-accounts/${archiving.id}`, { onFinish: () => (archiving = null) });
    }}
    onCancel={() => (archiving = null)}
/>
