<script lang="ts" module>
    import { messages } from '@/lib/i18n';

    export type GuideKey = keyof typeof messages.guides;
</script>

<script lang="ts">
    import { t } from '@/lib/i18n';
    import CircleHelp from '@lucide/svelte/icons/circle-help';
    import { Button } from '@/components/ui/button';
    import * as Dialog from '@/components/ui/dialog';

    interface Props {
        guide: GuideKey;
        title: string;
    }

    let { guide, title }: Props = $props();

    let open = $state(false);
    const steps = $derived(Object.values(messages.guides[guide].steps));
</script>

<Button variant="ghost" size="sm" class="text-subtle" onclick={() => (open = true)}>
    <CircleHelp />{t('guide.open')}
</Button>

<Dialog.Root bind:open>
    <Dialog.Content class="sm:max-w-lg">
        <Dialog.Header>
            <Dialog.Title>{t('guide.title', { page: title })}</Dialog.Title>
            <Dialog.Description>{t(`guides.${guide}.summary`)}</Dialog.Description>
        </Dialog.Header>

        <ol class="flex flex-col gap-3">
            {#each steps as step, i (i)}
                <li class="flex gap-3 text-sm text-foreground">
                    <span class="font-mono text-xs leading-5 text-muted-foreground tabular-nums">{i + 1}</span>
                    <span>{step}</span>
                </li>
            {/each}
        </ol>

        <Dialog.Footer>
            <Button onclick={() => (open = false)}>{t('guide.done')}</Button>
        </Dialog.Footer>
    </Dialog.Content>
</Dialog.Root>
