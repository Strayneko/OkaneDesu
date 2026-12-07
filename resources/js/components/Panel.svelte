<script lang="ts">
    import type { Snippet } from 'svelte';
    import { cn } from '@/lib/utils';

    interface Props {
        title?: string;
        description?: string;
        /** Let lists and tables run edge to edge under the header. */
        flush?: boolean;
        class?: string;
        actions?: Snippet;
        children: Snippet;
        /** Lets the tour highlight this panel */
        'data-tour'?: string;
    }

    let { title, description, flush = false, class: className, actions, children, 'data-tour': tourTarget }: Props = $props();
</script>

<section class={cn('flex min-w-0 flex-col rounded-xl border bg-card', !flush && 'gap-4 p-5', className)} data-tour={tourTarget}>
    {#if title || actions}
        <div class={cn('flex items-start justify-between gap-4', flush && 'px-5 pt-5 pb-4')}>
            <div class="flex min-w-0 flex-col gap-0.5">
                {#if title}<h2 class="text-[15px] leading-5 font-medium">{title}</h2>{/if}
                {#if description}<p class="text-xs text-muted-foreground">{description}</p>{/if}
            </div>
            {#if actions}<div class="-my-1 flex shrink-0 items-center gap-1">{@render actions()}</div>{/if}
        </div>
    {/if}
    {@render children()}
</section>
