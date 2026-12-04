<script lang="ts">
    import { Link, router } from '@inertiajs/svelte';
    import { Badge } from '@/components/ui/badge';
    import { Button, buttonVariants } from '@/components/ui/button';
    import * as Table from '@/components/ui/table';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { dateTime, money } from '@/lib/format';
    import type { Account } from '@/types';

    interface Props {
        accounts: Account[];
    }

    let { accounts }: Props = $props();

    function archive(account: Account) {
        if (confirm(`Archive ${account.name}? Its transactions are kept.`)) {
            router.delete(`/financial-accounts/${account.id}`);
        }
    }
</script>

<AppLayout title="Accounts">
    <div class="flex justify-end">
        <Link href="/financial-accounts/create" class={buttonVariants()}>New account</Link>
    </div>

    <Table.Root>
        <Table.Header>
            <Table.Row>
                <Table.Head>Name</Table.Head>
                <Table.Head>Kind</Table.Head>
                <Table.Head>Bank / number</Table.Head>
                <Table.Head class="text-right">Opening balance</Table.Head>
                <Table.Head class="text-right">Confirmed balance</Table.Head>
                <Table.Head></Table.Head>
            </Table.Row>
        </Table.Header>
        <Table.Body>
            {#each accounts as account (account.id)}
                <Table.Row class={account.archived_at ? 'opacity-60' : ''}>
                    <Table.Cell class="font-medium">
                        {account.name}
                        {#if account.archived_at}<Badge variant="secondary">Archived</Badge>{/if}
                    </Table.Cell>
                    <Table.Cell class="capitalize">{account.kind}</Table.Cell>
                    <Table.Cell>{[account.bank?.toUpperCase(), account.account_mask].filter(Boolean).join(' · ')}</Table.Cell>
                    <Table.Cell class="text-right">{money(account.opening_balance, account.currency)}</Table.Cell>
                    <Table.Cell class="text-right">
                        {#if account.confirmed_balance !== null}
                            {money(account.confirmed_balance, account.currency)}
                            {#if account.confirmed_balance_at}
                                <div class="text-xs text-muted-foreground">{dateTime(account.confirmed_balance_at)}</div>
                            {/if}
                        {:else}—{/if}
                    </Table.Cell>
                    <Table.Cell class="text-right">
                        <Link href={`/financial-accounts/${account.id}/edit`} class={buttonVariants({ variant: 'ghost', size: 'sm' })}>Edit</Link>
                        {#if !account.archived_at}
                            <Button variant="ghost" size="sm" onclick={() => archive(account)}>Archive</Button>
                        {/if}
                    </Table.Cell>
                </Table.Row>
            {:else}
                <Table.Row>
                    <Table.Cell colspan={6} class="text-center text-muted-foreground">
                        No accounts yet. <Link href="/financial-accounts/create" class="underline">Add one</Link>.
                    </Table.Cell>
                </Table.Row>
            {/each}
        </Table.Body>
    </Table.Root>
</AppLayout>
