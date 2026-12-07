<script lang="ts">
    import type { Snippet } from 'svelte';
    import PageGuide from '@/components/PageGuide.svelte';
    import type { GuideKey } from '@/lib/tour.svelte';

    interface Props {
        title: string;
        description?: string;
        guide?: GuideKey;
        actions?: Snippet;
        back?: Snippet;
    }

    let { title, description, guide, actions, back }: Props = $props();
</script>

<header class="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
    <div class="flex min-w-0 flex-col gap-1">
        {#if back}<div class="mb-2">{@render back()}</div>{/if}
        <h1 class="text-2xl font-medium text-foreground">{title}</h1>
        {#if description}<p class="max-w-2xl text-sm text-subtle">{description}</p>{/if}
    </div>
    {#if guide || actions}
        <div class="flex shrink-0 items-center gap-2">
            {#if guide}<PageGuide {guide} {title} />{/if}
            {#if actions}{@render actions()}{/if}
        </div>
    {/if}
</header>
