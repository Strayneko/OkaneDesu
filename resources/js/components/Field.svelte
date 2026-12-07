<script lang="ts">
    import type { Snippet } from 'svelte';
    import { Label } from '@/components/ui/label';
    import { cn } from '@/lib/utils';

    interface Props {
        id: string;
        label: string;
        hint?: string;
        error?: string;
        /** Marks the label with an asterisk; the input itself still needs `required` */
        required?: boolean;
        class?: string;
        children: Snippet;
    }

    let { id, label, hint, error, required = false, class: className, children }: Props = $props();
</script>

<!-- grid-cols-1 lets the column shrink, so nowrap content like the date picker's label can't push the field wider. -->
<div class={cn('grid min-w-0 grid-cols-1 content-start gap-1.5', className)}>
    <Label for={id} class="text-sm font-medium">
        {label}{#if required}<span class="ml-0.5 text-muted-foreground" aria-hidden="true">*</span>{/if}
    </Label>
    {@render children()}
    {#if error}
        <p class="text-xs text-negative">{error}</p>
    {:else if hint}
        <p class="text-xs text-muted-foreground">{hint}</p>
    {/if}
</div>
