<script lang="ts">
    import { router } from '@inertiajs/svelte';
    import ArrowUpRight from '@lucide/svelte/icons/arrow-up-right';
    import { Button } from '@/components/ui/button';
    import * as Dialog from '@/components/ui/dialog';

    interface Props {
        open: boolean;
        onClose: () => void;
    }

    let { open, onClose }: Props = $props();

    const steps = [
        {
            title: 'Welcome to OkaneDesu',
            body: 'The overview shows what you spent and earned this week or month, what is in each account, and anything waiting for you. The next steps set it up.',
            image: 'dashboard',
            href: '/dashboard',
        },
        {
            title: 'Add your accounts',
            body: 'Add each bank account, e-wallet and cash wallet with its masked number. Imported emails are matched to an account by that number.',
            image: 'financial-accounts',
            href: '/financial-accounts',
        },
        {
            title: 'Connect Gmail',
            body: 'Connect the Gmail account that gets your bank notifications, pick its bank under Banks, then press Sync now. Access is read-only.',
            image: 'integrations',
            href: '/integrations',
        },
        {
            title: 'Set up categories',
            body: 'Categories group your transactions so the overview can show where your money goes.',
            image: 'categories',
            href: '/categories',
        },
        {
            title: 'Let rules sort for you',
            body: 'Rules set the category of new and imported transactions by matching text like the counterparty. They run from the lowest priority number up, and the first match wins.',
            image: 'transaction-rules',
            href: '/transaction-rules',
        },
        {
            title: 'Review stuck emails',
            body: 'Emails that could not be recorded on their own wait here. Fix the cause, like a missing account, then reprocess, or record one with Manual process.',
            image: 'email-messages',
            href: '/email-messages',
        },
        {
            title: 'Check your transactions',
            body: 'Every transaction, imported or added by hand, grouped by day. Search, filter by date, account or category, or add one with New transaction.',
            image: 'transactions',
            href: '/transactions',
        },
    ];

    let index = $state(0);
    const step = $derived(steps[index]);
    const last = $derived(index === steps.length - 1);

    function close() {
        index = 0;
        onClose();
    }

    function go(href: string) {
        close();
        router.visit(href);
    }
</script>

<Dialog.Root {open} onOpenChange={(next) => !next && close()}>
    <Dialog.Content class="sm:max-w-2xl">
        <Dialog.Header>
            <p class="font-mono text-xs text-muted-foreground tabular-nums">Step {index + 1} of {steps.length}</p>
            <Dialog.Title>{step.title}</Dialog.Title>
            <Dialog.Description>{step.body}</Dialog.Description>
        </Dialog.Header>

        <img
            src="/tutorial/{step.image}.png"
            alt="The {step.title.toLowerCase()} screen"
            width="1024"
            height="576"
            class="aspect-video w-full rounded-lg border object-cover object-top"
        />

        <div class="flex justify-center gap-1.5" aria-hidden="true">
            {#each steps as s, i (s.image)}
                <span class="h-1.5 w-4 rounded-sm transition-colors duration-150 {i === index ? 'bg-primary' : 'bg-muted'}"></span>
            {/each}
        </div>

        <Dialog.Footer class="sm:justify-between">
            <Button variant="ghost" class="text-stamp hover:text-stamp" onclick={() => go(step.href)}>
                Open this page
                <ArrowUpRight />
            </Button>
            <div class="flex gap-2">
                {#if index > 0}
                    <Button variant="outline" onclick={() => index--}>Back</Button>
                {/if}
                {#if last}
                    <Button onclick={close}>Finish</Button>
                {:else}
                    <Button onclick={() => index++}>Next</Button>
                {/if}
            </div>
        </Dialog.Footer>
    </Dialog.Content>
</Dialog.Root>
