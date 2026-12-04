<script lang="ts">
    import type { Snippet } from 'svelte';
    import { cn } from '@/lib/utils';

    interface Props {
        tone?: 'neutral' | 'positive' | 'negative' | 'warning' | 'stamp';
        dot?: boolean;
        live?: boolean;
        class?: string;
        children: Snippet;
    }

    let { tone = 'neutral', dot = false, live = false, class: className, children }: Props = $props();

    const tones = {
        neutral: 'bg-muted text-subtle',
        positive: 'bg-positive/10 text-positive',
        negative: 'bg-negative/10 text-negative',
        warning: 'bg-warning/12 text-warning',
        stamp: 'bg-stamp/10 text-stamp',
    };
</script>

<span
    class={cn(
        'inline-flex h-5 shrink-0 items-center gap-1.5 rounded-md px-1.5 text-xs font-medium whitespace-nowrap',
        tones[tone],
        className,
    )}
>
    {#if dot || live}
        <span class={cn('size-1.5 rounded-full bg-current', live && 'animate-pulse')}></span>
    {/if}
    {@render children()}
</span>
