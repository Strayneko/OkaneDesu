<script lang="ts">
    import { page, router } from '@inertiajs/svelte';
    import { Badge } from '@/components/ui/badge';
    import { Button } from '@/components/ui/button';
    import * as Table from '@/components/ui/table';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { dateTime } from '@/lib/format';
    import type { EmailMessage, SharedProps } from '@/types';

    interface Props {
        emails: EmailMessage[];
    }

    let { emails }: Props = $props();

    let status = $derived((page.props as unknown as SharedProps).status);

    function post(email: EmailMessage, action: 'reprocessings' | 'dismissals') {
        router.post(`/email-messages/${email.id}/${action}`, {}, { preserveScroll: true });
    }
</script>

<AppLayout title="Review">
    {#if status}
        <p class="rounded-md border bg-muted px-4 py-2 text-sm">{status}</p>
    {/if}

    <p class="text-sm text-muted-foreground">
        MyBCA emails that couldn't be recorded automatically. Fix the cause (for example a rule or the account), then
        reprocess, or dismiss the email and enter the transaction by hand.
    </p>

    <Table.Root>
        <Table.Header>
            <Table.Row>
                <Table.Head>Received</Table.Head>
                <Table.Head>Subject</Table.Head>
                <Table.Head>Status</Table.Head>
                <Table.Head>Reason</Table.Head>
                <Table.Head class="text-right">Actions</Table.Head>
            </Table.Row>
        </Table.Header>
        <Table.Body>
            {#each emails as email (email.id)}
                <Table.Row>
                    <Table.Cell class="whitespace-nowrap">{dateTime(email.received_at)}</Table.Cell>
                    <Table.Cell class="max-w-xs truncate" title={email.subject}>{email.subject}</Table.Cell>
                    <Table.Cell>
                        <Badge variant={email.status === 'failed' ? 'destructive' : 'secondary'}>
                            {email.status === 'failed' ? 'Failed' : 'Needs review'}
                        </Badge>
                    </Table.Cell>
                    <Table.Cell class="max-w-md whitespace-normal text-sm">{email.error ?? ''}</Table.Cell>
                    <Table.Cell class="text-right whitespace-nowrap">
                        <Button variant="outline" size="sm" onclick={() => post(email, 'reprocessings')}>Reprocess</Button>
                        <Button variant="ghost" size="sm" onclick={() => post(email, 'dismissals')}>Dismiss</Button>
                    </Table.Cell>
                </Table.Row>
            {:else}
                <Table.Row>
                    <Table.Cell colspan={5} class="text-center text-muted-foreground">Nothing to review.</Table.Cell>
                </Table.Row>
            {/each}
        </Table.Body>
    </Table.Root>
</AppLayout>
