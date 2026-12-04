<script lang="ts">
    import CircleAlert from '@lucide/svelte/icons/circle-alert';
    import Info from '@lucide/svelte/icons/info';
    import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
    import type { Snippet } from 'svelte';
    import { cn } from '@/lib/utils';

    interface Props {
        tone?: 'info' | 'warning' | 'negative';
        class?: string;
        children: Snippet;
        actions?: Snippet;
    }

    let { tone = 'info', class: className, children, actions }: Props = $props();

    const styles = {
        info: { box: 'border-border bg-card', icon: Info, iconClass: 'text-stamp' },
        warning: { box: 'border-warning/25 bg-warning/8', icon: TriangleAlert, iconClass: 'text-warning' },
        negative: { box: 'border-negative/25 bg-negative/8', icon: CircleAlert, iconClass: 'text-negative' },
    };
    const style = $derived(styles[tone]);
</script>

<div
    role={tone === 'info' ? 'status' : 'alert'}
    class={cn('flex items-start gap-3 rounded-lg border px-4 py-3 text-sm', style.box, className)}
>
    <style.icon class={cn('mt-0.5 size-4 shrink-0', style.iconClass)} />
    <div class="min-w-0 flex-1 text-foreground">{@render children()}</div>
    {#if actions}<div class="-my-1 flex shrink-0 items-center gap-2">{@render actions()}</div>{/if}
</div>
