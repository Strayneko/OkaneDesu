<script lang="ts">
    import { messages, t } from '@/lib/i18n';
    import { router } from '@inertiajs/svelte';
    import ArrowUpRight from '@lucide/svelte/icons/arrow-up-right';
    import { Button } from '@/components/ui/button';
    import * as Dialog from '@/components/ui/dialog';

    interface Props {
        open: boolean;
        onClose: () => void;
    }

    let { open, onClose }: Props = $props();

    const steps: { key: keyof typeof messages.tutorial.steps; image: string; href: string }[] = [
        {
            key: 'dashboard',
            image: 'dashboard',
            href: '/dashboard',
        },
        {
            key: 'accounts',
            image: 'financial-accounts',
            href: '/financial-accounts',
        },
        {
            key: 'gmail',
            image: 'integrations',
            href: '/integrations',
        },
        {
            key: 'categories',
            image: 'categories',
            href: '/categories',
        },
        {
            key: 'rules',
            image: 'transaction-rules',
            href: '/transaction-rules',
        },
        {
            key: 'email_review',
            image: 'email-messages',
            href: '/email-messages',
        },
        {
            key: 'transactions',
            image: 'transactions',
            href: '/transactions',
        },
    ];

    let index = $state(0);
    const step = $derived(steps[index]);
    const title = $derived(t(`tutorial.steps.${step.key}.title`));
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
            <p class="font-mono text-xs text-muted-foreground tabular-nums">{t('tutorial.step', { current: index + 1, total: steps.length })}</p>
            <Dialog.Title>{title}</Dialog.Title>
            <Dialog.Description>{t(`tutorial.steps.${step.key}.body`)}</Dialog.Description>
        </Dialog.Header>

        <img
            src="/tutorial/{step.image}.png"
            alt={title}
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
                {t('tutorial.open_page')}
                <ArrowUpRight />
            </Button>
            <div class="flex gap-2">
                {#if index > 0}
                    <Button variant="outline" onclick={() => index--}>{t('tutorial.back')}</Button>
                {/if}
                {#if last}
                    <Button onclick={close}>{t('tutorial.finish')}</Button>
                {:else}
                    <Button onclick={() => index++}>{t('tutorial.next')}</Button>
                {/if}
            </div>
        </Dialog.Footer>
    </Dialog.Content>
</Dialog.Root>
