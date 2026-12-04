<script lang="ts">
    import type { Snippet } from 'svelte';

    interface Props {
        /** A translated message; each `{name}` left in it is rendered with the snippet of that name. */
        text: string;
        [name: string]: Snippet | string;
    }

    let { text, ...snippets }: Props = $props();

    const parts = $derived(text.split(/\{(\w+)\}/));
</script>

{#each parts as part, index (index)}{#if index % 2 === 0}{part}{:else if typeof snippets[part] === 'function'}{@render (snippets[part] as Snippet)()}{:else}{`{${part}}`}{/if}{/each}
