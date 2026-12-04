<script lang="ts">
    import type { Snippet } from 'svelte';
    import { Label } from '@/components/ui/label';

    interface Props {
        id: string;
        label: string;
        error?: string;
        children: Snippet;
    }

    let { id, label, error, children }: Props = $props();
</script>

<div class="grid gap-2">
    <Label for={id}>{label}</Label>
    {@render children()}
    {#if error}<p class="text-sm text-destructive">{error}</p>{/if}
</div>
