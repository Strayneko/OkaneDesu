<script lang="ts">
    import { Form, InfiniteScroll, page, router } from '@inertiajs/svelte';
    import ExternalLink from '@lucide/svelte/icons/external-link';
    import PenLine from '@lucide/svelte/icons/pen-line';
    import MailCheck from '@lucide/svelte/icons/mail-check';
    import RotateCw from '@lucide/svelte/icons/rotate-cw';
    import EmptyState from '@/components/EmptyState.svelte';
    import PageHeader from '@/components/PageHeader.svelte';
    import Tag from '@/components/Tag.svelte';
    import { SvelteSet } from 'svelte/reactivity';
    import TransactionFields from '@/components/TransactionFields.svelte';
    import { Button, buttonVariants } from '@/components/ui/button';
    import { Checkbox } from '@/components/ui/checkbox';
    import * as Dialog from '@/components/ui/dialog';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { dateTime } from '@/lib/format';
    import type { Account, Category, CursorPaginator, EmailMessage, ReviewEmail, Transaction } from '@/types';

    interface Props {
        /** Ten at a time; Load more appends the next ten */
        emails: CursorPaginator<ReviewEmail>;
        /** Gmail address of each connected integration, by integration id */
        mailboxes: Record<number, string>;
        accounts: Account[];
        categories: Category[];
    }

    let { emails, mailboxes, accounts, categories }: Props = $props();

    const waiting = $derived((page.props.review_count as number | undefined) ?? emails.data.length);
    const manyMailboxes = $derived(Object.keys(mailboxes).length > 1);

    /** Opens the message in Gmail, signed in as the inbox it was imported from. */
    function gmailUrl(email: EmailMessage): string {
        const mailbox = mailboxes[email.integration_id];
        const account = mailbox ? `?authuser=${encodeURIComponent(mailbox)}` : '';
        return `https://mail.google.com/mail/${account}#all/${email.gmail_message_id}`;
    }

    let manual = $state<ReviewEmail | null>(null);

    /** Only what the email states, with its account found by the masked number; the rest is left for the person. */
    function prefill({ draft }: ReviewEmail): Partial<Transaction> {
        const account = accounts.find((account) => !account.archived_at && account.account_mask === draft.account_mask);
        return {
            kind: draft.kind ?? undefined,
            amount: draft.amount ?? undefined,
            fee: draft.fee ?? undefined,
            description: draft.description ?? undefined,
            counterparty: draft.counterparty,
            occurred_at: draft.occurred_at ?? undefined,
            financial_account_id: account?.id,
        };
    }

    function post(email: EmailMessage, action: 'reprocessings' | 'dismissals') {
        router.post(`/email-messages/${email.id}/${action}`, {}, { preserveScroll: true });
    }

    const selected = new SvelteSet<number>();

    function toggle(id: number) {
        if (!selected.delete(id)) selected.add(id);
    }

    function reprocessMany(data: { all: true } | { ids: number[] }) {
        router.post('/email-reprocessings', data, { preserveScroll: true, onSuccess: () => selected.clear() });
    }

</script>

<AppLayout>
    <PageHeader
        title="Email review"
        description="Bank emails that couldn't be recorded on their own. Fix the cause, like a missing account or rule, then reprocess, or record one with Manual process. Click cards to reprocess several at once."
    >
        {#snippet actions()}
            {#if selected.size}
                <Button variant="ghost" onclick={() => selected.clear()}>Clear</Button>
                <Button onclick={() => reprocessMany({ ids: [...selected] })}><RotateCw />Reprocess {selected.size} selected</Button>
            {/if}
            {#if emails.data.length}
                <Button variant="outline" onclick={() => reprocessMany({ all: true })}><RotateCw />Reprocess all</Button>
            {/if}
        {/snippet}
    </PageHeader>

    {#if emails.data.length}
        <InfiniteScroll data="emails" manual as="ul" class="flex flex-col gap-3">
            {#snippet next({ loading, fetch, hasMore })}
                {#if hasMore}
                    <div class="mt-4 flex flex-col items-center gap-2">
                        <Button variant="outline" onclick={fetch} disabled={loading}>
                            {loading ? 'Loading…' : 'Load more'}
                        </Button>
                        <span class="text-xs text-muted-foreground">Showing {emails.data.length} of {waiting}</span>
                    </div>
                {/if}
            {/snippet}
            {#each emails.data as email (email.id)}
                {@const isSelected = selected.has(email.id)}
                <!-- The checkbox is the keyboard path; clicking anywhere on the card is a shortcut for it. -->
                <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
                <li
                    class={[
                        'flex cursor-pointer flex-col gap-4 rounded-xl border bg-card p-5 transition-colors duration-150 md:flex-row md:items-start',
                        isSelected ? 'border-primary ring-1 ring-primary' : 'hover:border-foreground/20',
                    ]}
                    onclick={() => {
                        // Selecting text, like an error to copy, shouldn't also select the card.
                        if (!window.getSelection()?.toString()) toggle(email.id);
                    }}
                >
                    <div class="flex min-w-0 flex-1 flex-col gap-2">
                        <div class="flex flex-wrap items-center gap-2">
                            <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
                            <span class="flex" onclick={(event) => event.stopPropagation()}>
                                <Checkbox checked={isSelected} onCheckedChange={() => toggle(email.id)} aria-label="Select {email.subject}" />
                            </span>
                            <Tag tone={email.status === 'failed' ? 'negative' : 'warning'} dot>
                                {email.status === 'failed' ? 'Failed' : 'Needs review'}
                            </Tag>
                            <Tag tone="neutral">{email.bank.toUpperCase()}</Tag>
                            <span class="text-xs text-muted-foreground">{dateTime(email.received_at)}</span>
                        </div>
                        <h2 class="truncate text-sm font-medium" title={email.subject}>{email.subject}</h2>
                        <p class="truncate text-xs text-muted-foreground">
                            From <span class="font-mono">{email.sender}</span>{#if manyMailboxes && mailboxes[email.integration_id]}
                                &nbsp;to <span class="font-mono">{mailboxes[email.integration_id]}</span>{/if}
                        </p>
                        {#if email.error}
                            <p class="rounded-lg bg-muted px-3 py-2 text-sm text-subtle">{email.error}</p>
                        {/if}
                    </div>
                    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
                    <div class="flex shrink-0 flex-wrap gap-2" onclick={(event) => event.stopPropagation()}>
                        <a
                            href={gmailUrl(email)}
                            target="_blank"
                            rel="noopener noreferrer"
                            class={buttonVariants({ variant: 'ghost', size: 'sm' })}
                        >
                            <ExternalLink />Open in Gmail
                        </a>
                        <Button variant="outline" size="sm" onclick={() => (manual = email)}><PenLine />Manual process</Button>
                        <Button variant="outline" size="sm" onclick={() => post(email, 'reprocessings')}><RotateCw />Reprocess</Button>
                        <Button variant="ghost" size="sm" onclick={() => post(email, 'dismissals')}>Dismiss</Button>
                    </div>
                </li>
            {/each}
        </InfiniteScroll>
    {:else}
        <div class="rounded-xl border bg-card">
            <EmptyState icon={MailCheck} title="Nothing to review">Every imported email was recorded as a transaction.</EmptyState>
        </div>
    {/if}
</AppLayout>


<Dialog.Root open={manual !== null} onOpenChange={(open) => !open && (manual = null)}>
    <Dialog.Content class="max-h-[90vh] overflow-y-auto sm:max-w-2xl">
        <Dialog.Header>
            <Dialog.Title>Manual process</Dialog.Title>
            <Dialog.Description>
                Filled in from the email where it could be read. Fill in what's empty, check the rest, then add the transaction. The email is marked processed.
            </Dialog.Description>
        </Dialog.Header>
        {#if manual}
            <Form
                action="/email-messages/{manual.id}/transactions"
                method="post"
                options={{ preserveScroll: true }}
                onSuccess={() => (manual = null)}
                class="flex flex-col gap-8"
            >
                {#snippet children({ errors, processing })}
                    <TransactionFields {errors} {accounts} {categories} values={prefill(manual!)} guess={false} />
                    <Dialog.Footer>
                        <Button variant="ghost" onclick={() => (manual = null)}>Cancel</Button>
                        <Button type="submit" disabled={processing}>Add transaction</Button>
                    </Dialog.Footer>
                {/snippet}
            </Form>
        {/if}
    </Dialog.Content>
</Dialog.Root>
