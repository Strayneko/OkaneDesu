<script lang="ts">
    import { Form, page, router } from '@inertiajs/svelte';
    import { Badge } from '@/components/ui/badge';
    import { Button, buttonVariants } from '@/components/ui/button';
    import * as Card from '@/components/ui/card';
    import { Checkbox } from '@/components/ui/checkbox';
    import * as Dialog from '@/components/ui/dialog';
    import { Label } from '@/components/ui/label';
    import * as Table from '@/components/ui/table';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { dateTime } from '@/lib/format';
    import type { Integration, SharedProps, SyncRun } from '@/types';

    interface Props {
        integrations: Integration[];
        runs: SyncRun[];
        google_configured: boolean;
        sender_configured: boolean;
    }

    let { integrations, runs, google_configured, sender_configured }: Props = $props();

    let disconnecting = $state<Integration | null>(null);
    let status = $derived((page.props as unknown as SharedProps).status);

    const statusVariant = {
        active: 'default',
        succeeded: 'default',
        running: 'secondary',
        revoked: 'destructive',
        error: 'destructive',
        failed: 'destructive',
    } as const;

    function emailOf(run: SyncRun): string {
        return integrations.find((integration) => integration.id === run.integration_id)?.email ?? '';
    }

    function duration(run: SyncRun): string {
        if (!run.finished_at) return '—';
        const seconds = Math.round((Date.parse(run.finished_at) - Date.parse(run.started_at)) / 1000);
        return seconds < 60 ? `${seconds}s` : `${Math.floor(seconds / 60)}m ${seconds % 60}s`;
    }
</script>

<AppLayout title="Integrations">
    {#if status}
        <p class="rounded-md border bg-muted px-4 py-2 text-sm">{status}</p>
    {/if}

    {#if !google_configured || !sender_configured}
        <p class="rounded-md border border-amber-300 bg-amber-50 px-4 py-2 text-sm text-amber-900">
            {#if !google_configured}Set <code>GOOGLE_CLIENT_ID</code> and <code>GOOGLE_CLIENT_SECRET</code> to connect Gmail.{/if}
            {#if !sender_configured}Set <code>MYBCA_SENDER</code> so syncs know which emails to import.{/if}
        </p>
    {/if}

    <Card.Root>
        <Card.Header>
            <Card.Title>Gmail</Card.Title>
            <Card.Description>Reads MyBCA notification emails (read-only access).</Card.Description>
        </Card.Header>
        <Card.Content class="flex flex-col gap-4">
            {#each integrations as integration (integration.id)}
                <div class="flex flex-wrap items-center justify-between gap-4 rounded-md border p-4">
                    <div class="flex flex-col gap-1">
                        <div class="flex items-center gap-2 font-medium">
                            {integration.email}
                            <Badge variant={statusVariant[integration.status]} class="capitalize">{integration.status}</Badge>
                        </div>
                        <div class="text-sm text-muted-foreground">
                            Last synced: {integration.last_synced_at ? dateTime(integration.last_synced_at) : 'never'}
                        </div>
                        {#if integration.last_error}
                            <div class="text-sm text-destructive">{integration.last_error}</div>
                        {/if}
                    </div>
                    <div class="flex gap-2">
                        {#if integration.status === 'active'}
                            <Button
                                variant="outline"
                                size="sm"
                                onclick={() => router.post(`/integrations/${integration.id}/sync-runs`, {}, { preserveScroll: true })}
                            >
                                Sync now
                            </Button>
                        {:else}
                            <a href="/integrations/gmail/connect" class={buttonVariants({ size: 'sm' })}>Reconnect Gmail</a>
                        {/if}
                        <Button variant="ghost" size="sm" onclick={() => (disconnecting = integration)}>Disconnect</Button>
                    </div>
                </div>
            {:else}
                <p class="text-sm text-muted-foreground">No Gmail account connected.</p>
            {/each}

            {#if google_configured}
                <a href="/integrations/gmail/connect" class={`${buttonVariants({ variant: integrations.length ? 'outline' : 'default' })} self-start`}>
                    Connect {integrations.length ? 'another' : ''} Gmail account
                </a>
            {/if}
        </Card.Content>
    </Card.Root>

    <h2 class="text-sm font-medium">Sync history</h2>
    <Table.Root>
        <Table.Header>
            <Table.Row>
                <Table.Head>Started</Table.Head>
                <Table.Head>Account</Table.Head>
                <Table.Head>Kind</Table.Head>
                <Table.Head>Status</Table.Head>
                <Table.Head>Duration</Table.Head>
                <Table.Head class="text-right">New emails</Table.Head>
                <Table.Head>Error</Table.Head>
            </Table.Row>
        </Table.Header>
        <Table.Body>
            {#each runs as run (run.id)}
                <Table.Row>
                    <Table.Cell>{dateTime(run.started_at)}</Table.Cell>
                    <Table.Cell>{emailOf(run)}</Table.Cell>
                    <Table.Cell class="capitalize">{run.kind}</Table.Cell>
                    <Table.Cell><Badge variant={statusVariant[run.status]} class="capitalize">{run.status}</Badge></Table.Cell>
                    <Table.Cell>{duration(run)}</Table.Cell>
                    <Table.Cell class="text-right">{run.messages_found}</Table.Cell>
                    <Table.Cell class="max-w-xs truncate text-destructive" title={run.error ?? ''}>{run.error ?? ''}</Table.Cell>
                </Table.Row>
            {:else}
                <Table.Row>
                    <Table.Cell colspan={7} class="text-center text-muted-foreground">No syncs yet.</Table.Cell>
                </Table.Row>
            {/each}
        </Table.Body>
    </Table.Root>
</AppLayout>

<Dialog.Root open={disconnecting !== null} onOpenChange={(open) => !open && (disconnecting = null)}>
    <Dialog.Content>
        <Dialog.Header>
            <Dialog.Title>Disconnect {disconnecting?.email}?</Dialog.Title>
            <Dialog.Description>Fintrack's access is revoked at Google and its imported emails are removed.</Dialog.Description>
        </Dialog.Header>
        {#if disconnecting}
            <Form
                action={`/integrations/${disconnecting.id}`}
                method="delete"
                options={{ preserveScroll: true }}
                onSuccess={() => (disconnecting = null)}
                class="flex flex-col gap-4"
            >
                {#snippet children({ processing })}
                    <div class="flex items-center gap-2">
                        <Checkbox id="delete_transactions" name="delete_transactions" value="1" />
                        <Label for="delete_transactions">Also delete transactions imported from this account</Label>
                    </div>
                    <Button type="submit" variant="destructive" class="self-start" disabled={processing}>Disconnect</Button>
                {/snippet}
            </Form>
        {/if}
    </Dialog.Content>
</Dialog.Root>
