<script lang="ts">
    import type { Component, Snippet } from 'svelte';

    interface Props {
        icon: Component;
        title: string;
        children?: Snippet;
        action?: Snippet;
    }

    let { icon: Icon, title, children, action }: Props = $props();
</script>

<div class="flex flex-col items-center gap-3 px-6 py-12 text-center">
    <div class="flex size-10 items-center justify-center rounded-lg border bg-muted text-muted-foreground">
        <Icon class="size-4" />
    </div>
    <div class="flex max-w-sm flex-col gap-1">
        <p class="text-sm font-medium">{title}</p>
        {#if children}<p class="text-sm text-subtle">{@render children()}</p>{/if}
    </div>
    {#if action}<div class="mt-1">{@render action()}</div>{/if}
</div>
